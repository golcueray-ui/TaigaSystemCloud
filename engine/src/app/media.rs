//! Bounded seekable reads, available only on the current live share.
use super::*;
use std::io::{Read, Seek, SeekFrom};

pub(super) fn range(dir: &Dir, path: &str, req: &Value, epoch: &str) -> Result<Value> {
    let checked = files::relative(dir, path)?;
    ensure!(dir.symlink_metadata(&checked)?.is_file(), "Dosya gerekli");
    let mut file = dir.open(checked)?.into_std();
    let meta = file.metadata()?;
    let size = meta.len();
    let modified = meta.modified()?;
    let stamp = format!(
        "{epoch}:{}:{}",
        size,
        modified.duration_since(std::time::UNIX_EPOCH)?.as_nanos()
    );
    let offset = req["offset"].as_u64().context("Konum yok")?;
    let count = req["count"].as_u64().context("Uzunluk yok")?;
    ensure!(offset <= size && count <= 256 * 1024, "Okuma sınırı");
    ensure!(count == 0 || req["stamp"] == stamp, "Dosya değişti");
    let mut bytes = vec![0; count.min(size - offset) as usize];
    file.seek(SeekFrom::Start(offset))?;
    file.read_exact(&mut bytes)?;
    let end = file.metadata()?;
    ensure!(
        end.len() == size && end.modified()? == modified,
        "Okuma sırasında değişti"
    );
    Ok(json!({"data":data_encoding::BASE64.encode(&bytes),"bytes":size,"stamp":stamp}))
}

#[cfg(test)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn media_addresses() -> Result<()> {
    use zeroize::Zeroizing;
    let t = tempfile::tempdir()?;
    let mut nodes = vec![];
    for (i, key) in ["TAIGA_TEST_A", "TAIGA_TEST_B"].iter().enumerate() {
        let ip = std::env::var(key)
            .unwrap_or_else(|_| "127.0.0.1".into())
            .parse()?;
        ensure!(crate::local(ip), "Özel ağ gerekli");
        let dir = t.path().join(i.to_string());
        std::fs::create_dir(&dir)?;
        let pass = Zeroizing::new(iroh::SecretKey::generate().public().to_string());
        let sess = Session::open(dir.join("device.tsc"), pass, true)?;
        nodes.push(Node::on_address(sess, dir, ip).await?);
    }
    let (a, b) = (&nodes[0], &nodes[1]);
    a.remember(b.id)?;
    b.remember(a.id)?;
    a.hint(b.id, b.address());
    let content = t.path().join("test.mp4");
    std::fs::write(&content, b"0123456789")?;
    let mut req =
        json!({"op":"range","path":"test.mp4","peer":b.id.to_string(),"offset":0,"count":0});
    assert!(a.command(req.clone()).await.is_err());
    b.command(json!({"op":"share","file":true,"peer":a.id.to_string(),"path":content}))
        .await?;
    let stat = a.command(req.clone()).await?;
    req["stamp"] = stat["stamp"].clone();
    req["offset"] = json!(7);
    req["count"] = json!(4096);
    assert_eq!(a.command(req.clone()).await?["data"], "Nzg5");
    req["count"] = json!(262145);
    assert!(a.command(req.clone()).await.is_err());
    req["count"] = json!(3);
    b.command(json!({"op":"share","peer":a.id.to_string()}))
        .await?;
    assert!(a.command(req.clone()).await.is_err());
    b.command(json!({"op":"share","file":true,"peer":a.id.to_string(),"path":content}))
        .await?;
    // Even the exact same file requires a new read session after a grant changes.
    assert!(a.command(req.clone()).await.is_err());
    req["count"] = json!(0);
    req["stamp"] = a.command(req.clone()).await?["stamp"].clone();
    req["count"] = json!(3);
    assert_eq!(a.command(req.clone()).await?["data"], "Nzg5");
    std::fs::write(&content, b"changed file")?;
    assert!(a.command(req).await.is_err());
    for n in nodes {
        n.endpoint().close().await;
        n.store.shutdown().await?;
    }
    Ok(())
}
