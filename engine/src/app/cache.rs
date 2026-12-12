//! The Blob store is a receiver cache. Inbox, mirror versions and Cloud
//! objects have independent, verified copies outside this directory.
use super::*;
use iroh_blobs::store::{
    GcConfig, ProtectOutcome,
    fs::options::{CrashConsistency, Options},
};

pub(super) async fn open(
    path: PathBuf,
    queue: Arc<jobs::Queue>,
    interval: Duration,
) -> Result<FsStore> {
    let mut options = Options::new(&path);
    options.crash_consistency = CrashConsistency::PowerLoss;
    options.gc = Some(GcConfig {
        interval,
        add_protected: Some(Arc::new(move |live| {
            let queue = queue.clone();
            Box::pin(async move {
                for j in queue.snapshot() {
                    if matches!(j.status, jobs::Status::Done | jobs::Status::Cancelled) {
                        continue;
                    }
                    if let Some(hash) = j.hash {
                        let Ok(hash) = hash.parse::<Hash>() else {
                            return ProtectOutcome::Abort;
                        };
                        live.insert(hash);
                    }
                }
                ProtectOutcome::Continue
            })
        })),
    });
    Ok(FsStore::load_with_opts(path.join("blobs.db"), options).await?)
}

#[cfg(test)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cache_retains_resumable_jobs() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let path = tmp.path().join("cache");
    let queue = Arc::new(jobs::Queue::open(tmp.path())?);
    let store = open(path.clone(), queue.clone(), Duration::from_secs(3600)).await?;
    let peer = iroh::SecretKey::generate().public();
    let job = queue.add(peer, "keep", "get", "keep", Some("epoch"))?;
    queue.update(job, |j| {
        j.status = jobs::Status::Running;
        Ok(())
    })?;
    let a = store.blobs().add_slice("keep").temp_tag().await?;
    let b = store.blobs().add_slice("drop").temp_tag().await?;
    let keep = a.hash();
    let discard = b.hash();
    queue.pin(job, keep, 4)?;
    let file = tmp.path().join("published");
    files::publish(&store, discard, 4, &file).await?;
    drop((a, b));
    store.sync_db().await?;
    store.shutdown().await?;
    drop((queue, store));
    let queue = Arc::new(jobs::Queue::open(tmp.path())?);
    assert_eq!(queue.snapshot()[0].status, jobs::Status::Waiting);
    queue.control(job, "pause")?;
    let store = open(path, queue.clone(), Duration::from_millis(100)).await?;
    timeout(Duration::from_secs(5), async {
        while store.remote().local(discard).await.unwrap().local_bytes() > 0 {
            sleep(Duration::from_millis(40)).await;
        }
    })
    .await?;
    assert_eq!(store.remote().local(keep).await?.local_bytes(), 4);
    assert_eq!(std::fs::read(&file)?, b"drop");
    store.shutdown().await?;
    Ok(())
}

#[cfg(test)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn reopen_partial_blob() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let dir = tmp.path();
    let a = super::tests::device(dir.join("a")).await?;
    let b = super::tests::device(dir.join("b")).await?;
    a.remember(b.id)?;
    b.remember(a.id)?;
    b.hint(a.id, a.address());
    let src = dir.join("src");
    std::fs::create_dir(&src)?;
    let bytes = vec![73u8; 8 * 1024 * 1024];
    std::fs::write(src.join("video"), &bytes)?;
    a.command(json!({"op":"share","peer":b.id.to_string(),"path":src}))
        .await?;
    let get = || b.trusted(a.id, json!({"op":"get","path":"video"}), WAIT);
    let (conn, meta) = get().await?;
    let hash = field(&meta, "hash")?.parse::<Hash>()?;
    let size = bytes.len() as u64;
    let queue = Arc::new(jobs::Queue::open(dir)?);
    let job = queue.add(a.id, "video", "get", "video", Some("epoch"))?;
    queue.update(job, |j| {
        j.status = jobs::Status::Running;
        Ok(())
    })?;
    queue.pin(job, hash, size)?;
    let cache = dir.join("interrupted");
    let store = open(cache.clone(), queue.clone(), Duration::from_secs(600)).await?;
    let partial = files::receive(&store, conn.clone(), hash, size, |n| {
        if n >= 256 * 1024 {
            conn.close(1u32.into(), b"stop");
        }
    })
    .await;
    assert!(partial.is_err());
    store.shutdown().await?;
    drop((store, queue));
    let queue = Arc::new(jobs::Queue::open(dir)?);
    assert_eq!(
        queue.snapshot()[0].hash.as_deref(),
        Some(hash.to_hex().as_str())
    );
    let store = open(cache, queue, Duration::from_secs(600)).await?;
    let have = store.remote().local(hash).await?.local_bytes();
    assert!(have > 0 && have < size, "{have} cached bytes");
    let (conn, meta) = get().await?;
    assert_eq!(meta["hash"], hash.to_hex());
    files::receive(&store, conn.clone(), hash, size, |_| {}).await?;
    conn.close(0u32.into(), b"done");
    files::publish(&store, hash, size, &dir.join("out")).await?;
    assert_eq!(std::fs::read(dir.join("out"))?, bytes);
    store.shutdown().await?;
    for node in [a, b] {
        node.endpoint().close().await;
        node.store.shutdown().await?;
    }
    Ok(())
}
