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
fn verify_object(dir: &Dir, hash: Hash, bytes: u64) -> Result<()> {
    let mut input = dir.open(files::relative(dir, &hash.to_hex())?)?;
    ensure!(
        input.metadata()?.len() == bytes
            && blake3::Hasher::new()
                .update_reader(&mut input)?
                .finalize()
                .as_bytes()
                == hash.as_bytes(),
        "Cloud nesnesi hasarlı"
    );
    Ok(())
}
// This index is append-only. Freeze its length while paging so a new version
// cannot shift results between pages. Never enumerate the backing disk.
fn page(index: &[Value], req: &Value) -> Result<Value> {
    use std::collections::{BTreeMap, HashMap, HashSet};
    const LIMIT: usize = 100;
    let snapshot = usize::try_from(req["snapshot"].as_u64().unwrap_or(index.len() as u64))?;
    ensure!(snapshot <= index.len(), "Dizin değişti, yenileyin");
    let query = req["query"].as_str().unwrap_or("").trim().to_lowercase();
    ensure!(query.len() <= 1024, "Arama uzun");
    let mode = req["mode"].as_str().unwrap_or("all");
    ensure!(
        matches!(mode, "all" | "current" | "duplicates" | "largest"),
        "Filtre geçersiz"
    );
    let offset = usize::try_from(req["offset"].as_u64().unwrap_or(0))?;
    let mut names = HashSet::new();
    let mut counts = HashMap::new();
    let mut categories = BTreeMap::<&str, u64>::new();
    let (mut logical, mut unique, mut historic) = (0u64, 0u64, 0u64);
    let mut rows = Vec::new();
    for row in index[..snapshot].iter().rev() {
        let name = field(row, "name")?;
        let hash = field(row, "hash")?;
        let category = field(row, "category")?;
        let bytes = row["bytes"].as_u64().context("Boyut eksik")?;
        let current = names.insert(name);
        let count = counts.entry(hash).or_insert((bytes, 0usize));
        ensure!(count.0 == bytes, "Dizin tutarsız");
        if current {
            count.1 += 1;
            logical = logical.checked_add(bytes).context("Boyut sınırı")?;
            *categories.entry(category).or_default() += bytes;
        }
        if (mode == "all" || current)
            && (query.is_empty()
                || name.to_lowercase().contains(&query)
                || category.to_lowercase().contains(&query))
        {
            rows.push((row, hash, bytes, current));
        }
    }
    for &(bytes, refs) in counts.values() {
        unique = unique.checked_add(bytes).context("Boyut sınırı")?;
        if refs == 0 {
            historic += bytes;
        }
    }
    if mode == "duplicates" {
        rows.retain(|r| counts[r.1].1 > 1);
    }
    if mode == "largest" {
        rows.sort_by_key(|r| std::cmp::Reverse(r.2));
    }
    ensure!(offset <= rows.len(), "Sayfa değişti, yenileyin");
    let mut items = Vec::new();
    for &(row, hash, _, current) in rows.iter().skip(offset).take(LIMIT) {
        let mut item = row.clone();
        item.as_object_mut().context("Kayıt")?.remove("owner");
        item["copies"] = json!(counts[hash].1);
        item["current"] = json!(current);
        items.push(item);
    }
    Ok(
        json!({"snapshot":snapshot,"offset":offset,"limit":LIMIT,"matches":rows.len(),"items":items,
        "analysis":{"files":names.len(),"logical":logical,"unique":unique,"historic":historic,"categories":categories,
        "saved":logical-(unique-historic)}}),
    )
}

impl Node {
    fn versions(&self) -> Result<Vec<Value>> {
        let path = self.home.join("cloud.json");
        if !path.try_exists()? {
            return Ok(vec![]);
        }
        Ok(serde_json::from_reader(fs::File::open(path)?)?)
    }
    pub(super) fn cloud_list(&self, req: &Value) -> Result<Value> {
        let mut result = page(&self.versions()?, req)?;
        result["total"] = json!(fs2::total_space(&self.home)?);
        result["free"] = json!(fs2::available_space(&self.home)?);
        Ok(result)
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
        self.area("cloud")?;
        let object = dir.join(hash.to_hex());
        if !object.try_exists()? {
            ensure!(fs2::available_space(&dir)? >= bytes, "Cloud alanı yetersiz");
            let _protect = self.store.tags().temp_tag(hash).await?;
            files::receive(&self.store, conn, hash, bytes, |_| {}).await?;
            self.can_store(id)?;
            files::publish(&self.store, hash, bytes, &object).await?;
        } else {
            verify_object(&self.area("cloud")?, hash, bytes)?;
        }
        self.can_store(id)?;
        self.record(id, name, hash, bytes)
    }
    fn record(&self, id: EndpointId, name: &str, hash: Hash, bytes: u64) -> Result<Value> {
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
        let input = fs::canonicalize(path)?;
        ensure!(
            !input.starts_with(&self.home) && input.is_file(),
            "Dışarıdan bir dosya seçin"
        );
        let name = input.file_name().and_then(|n| n.to_str()).context("Ad")?;
        files::filename(name)?;
        self.offer(id, input.clone(), name, None).await
    }
    pub(super) async fn replicate(&self, issuer: EndpointId, req: &Value) -> Result<Value> {
        let _slot = self
            .replication
            .try_acquire()
            .context("Kopyalama sürüyor")?;
        let target: EndpointId = field(req, "target")?.parse()?;
        ensure!(target != issuer && target != self.id, "Farklı hedef seçin");
        if issuer != self.id {
            self.can_store(issuer)?;
            self.can_store(target)?;
            ensure!(
                self.state
                    .lock()
                    .unwrap()
                    .access
                    .get(&issuer)
                    .is_some_and(|a| a.delegate),
                "Aktarım başlatma izni yok"
            );
        }
        let (hash, name) = self.lookup(req)?;
        self.offer(
            target,
            self.home.join("cloud").join(hash.to_hex()),
            &name,
            Some(hash),
        )
        .await
    }
    fn lookup(&self, req: &Value) -> Result<(Hash, String)> {
        let hash: Hash = field(req, "hash")?.parse()?;
        let name = field(req, "name")?;
        files::filename(name)?;
        ensure!(
            self.versions()?
                .iter()
                .any(|r| r["hash"] == hash.to_hex() && r["name"] == name),
            "Sürüm bulunamadı"
        );
        files::relative(&self.area("cloud")?, &hash.to_hex())?;
        Ok((hash, name.to_owned()))
    }
    pub(super) fn cloud_save(&self, req: &Value) -> Result<Value> {
        let (hash, name) = self.lookup(req)?;
        let dest = req["dest"].as_str().unwrap_or(&name);
        files::filename(dest)?;
        let base = self.home.join("inbox").join(self.id.to_string());
        fs::create_dir_all(&base)?;
        ensure!(base.canonicalize()? == base, "Güvensiz hedef");
        let mut tmp = tempfile::NamedTempFile::new_in(&base)?;
        let mut src = self.area("cloud")?.open(hash.to_hex())?;
        std::io::copy(&mut src, &mut tmp)?;
        tmp.as_file().sync_all()?;
        ensure!(
            blake3::Hasher::new()
                .update_reader(tmp.reopen()?)?
                .finalize()
                .as_bytes()
                == hash.as_bytes(),
            "Sürüm hasarlı"
        );
        tmp.persist_noclobber(base.join(dest))?;
        Ok(json!(true))
    }
    async fn offer(
        &self,
        id: EndpointId,
        input: PathBuf,
        name: &str,
        expected: Option<Hash>,
    ) -> Result<Value> {
        let _slot = self.uploads.try_acquire().context("Yükleme sürüyor")?;
        let lease = if id == self.id {
            CancellationToken::new()
        } else {
            let lease = self.lease(id)?;
            ensure!(
                !self.state.lock().unwrap().session.support(id),
                "Destek cihazına Cloud kapalı"
            );
            lease
        };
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
        ensure!(
            expected.is_none_or(|h| h == tag.hash),
            "Kaynak sürümü hasarlı"
        );
        if id == self.id {
            let _slot = self.cloud_write.try_acquire().context("Cloud meşgul")?;
            let dir = self.area("cloud")?;
            let object = self.home.join("cloud").join(tag.hash.to_hex());
            if !object.try_exists()? {
                files::publish(&store, tag.hash, before.len(), &object).await?;
            } else {
                verify_object(&dir, tag.hash, before.len())?;
            }
            store.shutdown().await?;
            return self.record(id, name, tag.hash, before.len());
        }
        ensure!(!lease.is_cancelled(), "İzin iptal edildi");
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
            _=sleep(Duration::from_secs(1800))=>Err(anyhow::anyhow!("Cloud zaman aşımı")),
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
    #[test]
    fn cloud_analysis() -> Result<()> {
        let mut index = vec![];
        for i in 0..205 {
            index.push(json!({"name":format!("k{i}"),"hash":if i==0 {"old"}else{"same"},"category":"Belge","bytes":10,"owner":"secret"}));
        }
        index.push(json!({"name":"k0","hash":"new","category":"Video","bytes":70}));
        let r = page(&index, &json!({"mode":"largest"}))?;
        assert_eq!(
            r["analysis"],
            json!({"files":205,"logical":2110,"unique":90,"historic":10,"categories":{"Video":70,"Belge":2040},"saved":2030})
        );
        assert_eq!(r["items"][0]["bytes"], 70);
        assert_eq!(r["items"].as_array().unwrap().len(), 100);
        assert!(r["items"][0].get("owner").is_none());
        let last = page(
            &index,
            &json!({"mode":"duplicates","offset":200,"query":"BELGE"}),
        )?;
        assert_eq!(last["matches"], 204);
        assert_eq!(last["items"].as_array().unwrap().len(), 4);
        assert_eq!(
            page(&index, &json!({"snapshot":205,"query":"k0"}))?["items"][0]["hash"],
            "old"
        );
        assert!(page(&index, &json!({"snapshot":207})).is_err());
        index[1]["bytes"] = json!(1);
        assert!(page(&index, &json!({})).is_err());
        Ok(())
    }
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
        let list = json!({"op":"cloudList","peer":b.id.to_string(),"query":"TEST"});
        let one = send().await??;
        assert_eq!(send().await??, one);
        fs::write(&path, "iki")?;
        assert_eq!(send().await??["version"], 2);
        assert_eq!(b.versions()?.len(), 2);
        let remote = a.command(list.clone()).await?;
        assert_eq!(remote["matches"], 2);
        assert_eq!(remote["analysis"]["historic"], 3);
        assert_eq!(remote["analysis"]["logical"], 3);
        assert!(remote["items"][0].get("owner").is_none());
        let hash = one["hash"].as_str().unwrap();
        let job_id = a.queue.add(b.id, hash, "cloudGet", "old.txt", None)?;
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
        b.command(
            json!({"op":"permission","kind":"cloud","peer":a.id.to_string(),"enabled":false}),
        )
        .await?;
        assert!(a.command(list).await.is_err());
        for n in [a, b] {
            n.endpoint().close().await;
            n.store.shutdown().await?;
        }
        Ok(())
    }
}

#[cfg(test)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn three_device_copy() -> Result<()> {
    let t = tempfile::tempdir()?;
    let source = super::tests::device(t.path().join("source")).await?;
    let owner = super::tests::device(t.path().join("owner")).await?;
    let dest = super::tests::device(t.path().join("dest")).await?;
    for node in [&owner, &dest] {
        source.remember(node.id)?;
        node.remember(source.id)?;
        node.hint(source.id, source.address());
        source.hint(node.id, node.address());
        source
            .command(
                json!({"op":"permission","peer":node.id.to_string(),"kind":"cloud","enabled":true}),
            )
            .await?;
    }
    let file = t.path().join("test.txt");
    fs::write(&file, "örnek")?;
    let version = source.command(json!({"op":"cloudPut","path":file})).await?;
    let copy = json!({"op":"cloudCopy","peer":source.id.to_string(),"target":dest.id.to_string(),"hash":version["hash"],"name":"test.txt"});
    assert!(owner.command(copy.clone()).await.is_err());
    source
        .command(
            json!({"op":"permission","peer":owner.id.to_string(),"kind":"delegate","enabled":true}),
        )
        .await?;
    dest.command(
        json!({"op":"permission","peer":source.id.to_string(),"kind":"cloud","enabled":true}),
    )
    .await?;
    assert_eq!(owner.command(copy.clone()).await?["hash"], version["hash"]);
    assert!(owner.versions()?.is_empty());
    dest.cloud_save(&copy)?;
    assert!(dest.cloud_save(&copy).is_err());
    assert_eq!(
        fs::read_to_string(
            dest.home
                .join("inbox")
                .join(dest.id.to_string())
                .join("test.txt")
        )?,
        "örnek"
    );
    fs::write(
        dest.home.join("cloud").join(field(&version, "hash")?),
        "xxxxxx",
    )?;
    assert!(owner.command(copy.clone()).await.is_err());
    for n in [source, owner, dest] {
        n.endpoint().close().await;
        n.store.shutdown().await?;
    }
    Ok(())
}
