//! Shared, versioned object storage. Separate from live shares, mirrors and backups.
use super::*;
use iroh::protocol::ProtocolHandler;
use iroh_blobs::BlobsProtocol;
use std::fs;
use tokio_util::io::ReaderStream;

fn category(name: &str) -> &'static str {
    match name
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "jpg" | "jpeg" | "heic" | "webp" | "png" => "Fotoğraf",
        "mp4" | "mov" | "webm" | "mkv" => "Video",
        "docx" | "pdf" | "txt" | "xlsx" => "Belge",
        _ => "Diğer",
    }
}
impl Node {
    fn versions(&self) -> Result<Vec<Value>> {
        let path = self.home.join("cloud.json");
        if !path.try_exists()? {
            return Ok(vec![]);
        }
        Ok(serde_json::from_reader(fs::File::open(path)?)?)
    }
    pub(super) fn cloud_list(&self) -> Result<Value> {
        let mut items = self.versions()?;
        items.reverse();
        Ok(
            json!({"items":items,"total":fs2::total_space(&self.home)?,"free":fs2::available_space(&self.home)?}),
        )
    }
    pub(super) fn can_store(&self, id: EndpointId) -> Result<()> {
        ensure!(
            self.state
                .lock()
                .unwrap()
                .access
                .get(&id)
                .is_some_and(|a| a.cloud),
            "Cloud izni yok"
        );
        Ok(())
    }

    pub(super) async fn cloud_receive(
        &self,
        id: EndpointId,
        conn: Connection,
        req: &Value,
    ) -> Result<Value> {
        let _permit = self.cloud_write.try_acquire().context("Cloud meşgul")?;
        let name = field(req, "name")?;
        files::filename(name)?;
        let hash: Hash = field(req, "hash")?.parse()?;
        let bytes = req["bytes"].as_u64().context("Boyut eksik")?;
        let dir = self.home.join("cloud");
        fs::create_dir_all(&dir)?;
        let object = dir.join(hash.to_hex());
        if !object.try_exists()? {
            ensure!(fs2::available_space(&dir)? >= bytes, "Cloud alanı yetersiz");
            files::receive(&self.store, conn, hash, bytes, |_| {}).await?;
            self.can_store(id)?;
            files::publish(&self.store, hash, bytes, &object).await?;
        } else {
            ensure!(
                fs::symlink_metadata(&object)?.is_file() && object.metadata()?.len() == bytes,
                "Nesne uyuşmuyor"
            );
        }
        self.can_store(id)?;
        let mut index = self.versions()?;
        if let Some(record) = index.iter().rev().find(|r| r["name"] == name)
            && record["hash"] == hash.to_hex()
        {
            return Ok(record.clone());
        }
        let version = index.iter().filter(|v| v["name"] == name).count() + 1;
        let record = json!({"version":version,"at":jobs::now(),"name":name,"category":category(name),"hash":hash.to_hex(),"bytes":bytes,"owner":id.to_string()});
        index.push(record.clone());
        jobs::save(&self.home.join("cloud.json"), &index)?;
        Ok(record)
    }

    pub(super) async fn cloud_serve(
        &self,
        conn: Connection,
        req: &Value,
        tx: iroh::endpoint::SendStream,
    ) -> Result<()> {
        let hash: Hash = field(req, "path")?.parse()?;
        let path = hash.to_hex();
        ensure!(
            self.versions()?.iter().any(|v| v["hash"] == path),
            "Sürüm yok"
        );
        files::provide(&self.area("cloud")?, &path, &self.home, conn, tx).await
    }

    pub(super) async fn cloud_send(&self, id: EndpointId, path: &str) -> Result<Value> {
        let lease = self.lease(id)?;
        let input = fs::canonicalize(path)?;
        ensure!(
            !input.starts_with(&self.home) && input.is_file(),
            "Dışarıdan bir dosya seçin"
        );
        let name = input.file_name().and_then(|n| n.to_str()).context("Ad")?;
        files::filename(name)?;
        let file = fs::File::open(&input)?;
        let before = file.metadata()?;
        let tmp = tempfile::tempdir_in(&self.home)?;
        let store = FsStore::load(tmp.path()).await?;
        let tag = store
            .blobs()
            .add_stream(ReaderStream::new(tokio::fs::File::from_std(file)))
            .await
            .await?;
        ensure!(
            before.len() == input.metadata()?.len()
                && before.modified()? == input.metadata()?.modified()?,
            "Dosya değişti"
        );
        let hint = self.state.lock().unwrap().hints.get(&id).map(|v| v.0);
        let conn = self.dial(id, hint, true).await?;
        let (mut tx, mut rx) = timeout(WAIT, conn.open_bi()).await??;
        let offer =
            json!({"op":"cloudPut","name":name,"hash":tag.hash.to_hex(),"bytes":before.len()});
        tx.write_all(&serde_json::to_vec(&offer)?).await?;
        tx.finish()?;
        let provider = BlobsProtocol::new(&store, None);
        let result: Result<Value> = tokio::select! {biased;
            _=lease.cancelled()=>Err(anyhow::anyhow!("Yetki iptal edildi")),
            reply=rx.read_to_end(8192)=>serde_json::from_slice(&reply?).map_err(Into::into),
            _=provider.accept(conn.clone())=>Err(anyhow::anyhow!("Cloud oturumu kapandı"))
        };
        conn.close(0u32.into(), b"done");
        store.shutdown().await?;
        let record = result?;
        ensure!(
            record["hash"] == tag.hash.to_hex() && record["bytes"] == before.len(),
            "Cloud alındısı geçersiz"
        );
        Ok(record)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn versions_and_dedup() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let a = super::super::tests::device(temp.path().join("a")).await?;
        let b = super::super::tests::device(temp.path().join("b")).await?;
        a.remember(b.id)?;
        b.remember(a.id)?;
        a.hint(b.id, b.address());
        b.hint(a.id, a.address());
        let path = temp.path().join("test.txt");
        fs::write(&path, "bir")?;
        let send = || {
            timeout(
                Duration::from_secs(10),
                a.cloud_send(b.id, path.to_str().unwrap()),
            )
        };
        assert!(send().await?.is_err());
        b.command(json!({"op":"permission","kind":"cloud","peer":a.id.to_string(),"enabled":true}))
            .await?;
        let one = send().await??;
        assert_eq!(send().await??, one);
        fs::write(&path, "iki")?;
        assert_eq!(send().await??["version"], 2);
        assert_eq!(b.versions()?.len(), 2);
        let hash = one["hash"].as_str().unwrap();
        let job = jobs::Job {
            id: 0,
            peer: b.id.to_string(),
            path: hash.into(),
            source: "cloudGet".into(),
            name: "old.txt".into(),
            status: jobs::Status::Waiting,
            hash: None,
            bytes: None,
            updated: 0,
            error: None,
        };
        let job_id = a.queue.add(b.id, &job.path, &job.source, &job.name)?;
        a.queue.wake.notify_one();
        timeout(Duration::from_secs(8), async {
            while !a
                .queue
                .snapshot()
                .iter()
                .any(|j| j.id == job_id && j.status == jobs::Status::Done)
            {
                sleep(Duration::from_millis(30)).await;
            }
        })
        .await?;
        assert_eq!(
            fs::read_to_string(a.home.join("inbox").join(b.id.to_string()).join("old.txt"))?,
            "bir"
        );
        for n in [a, b] {
            n.endpoint().close().await;
            n.store.shutdown().await?;
        }
        Ok(())
    }
}
