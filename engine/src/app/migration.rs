// Copy only the selected live share. Never migrate identity, roles or local settings.
use super::*;
impl Node {
    pub(super) async fn migrate(&self, id: EndpointId, req: &Value) -> Result<Value> {
        let token = self.lease(id)?;
        let path = field(req, "path")?;
        if !path.is_empty() {
            for part in path.split('/') {
                files::filename(part)?;
            }
        }
        let epoch = self.share_id(id, &Value::Null).await?;
        let mut rows = self.walk(Some(id), path, "", 4096).await?;
        ensure!(!rows.is_empty(), "Kopyalanacak dosya yok");
        rows.sort_unstable_by(|a, b| a["path"].as_str().cmp(&b["path"].as_str()));
        let mut bytes = 0u64;
        let mut names = std::collections::HashSet::new();
        for row in &rows {
            ensure!(row["epoch"] == epoch, "Paylaşım değişti");
            let name = field(row, "path")?;
            ensure!(
                names.insert(name.to_lowercase()),
                "Aynı ada dönüşen dosyalar var"
            );
            bytes = bytes
                .checked_add(row["bytes"].as_u64().context("Boyut yok")?)
                .context("Boyut sınırı")?;
        }
        let free = fs2::available_space(&self.home)?;
        // Cache and verified destination can coexist until collection.
        let required = bytes.checked_mul(2).context("Alan hesabı")?;
        let digest = blake3::hash(&serde_json::to_vec(&(id.to_string(), path, &rows))?)
            .to_hex()
            .to_string();
        let s = self.state.lock().unwrap();
        ensure!(
            s.visible && !s.offline && !s.session.support(id) && !token.is_cancelled(),
            "Oturum kapandı"
        );
        if req["confirm"] != true {
            return Ok(
                json!({"digest":digest,"total":rows.len(),"bytes":bytes,"free":free,"required":required,
                "sample":rows.iter().take(8).map(|r|&r["path"]).collect::<Vec<_>>() }),
            );
        }
        ensure!(req["digest"] == digest, "İçerik değişti. Tekrar inceleyin.");
        ensure!(
            required <= free,
            "Önbellek ve doğrulanmış kopya için alan yetersiz"
        );
        let (count, batch) = self.queue.tree(id, &rows, &epoch, true)?;
        Ok(json!({"count":count,"batch":batch}))
    }
}
#[cfg(test)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn verified_migration() -> Result<()> {
    let root = tempfile::tempdir()?;
    let a = super::tests::device(root.path().join("new")).await?;
    let b = super::tests::device(root.path().join("old")).await?;
    a.remember(b.id)?;
    b.remember(a.id)?;
    a.hint(b.id, b.address());
    let src = root.path().join("personal");
    std::fs::create_dir_all(src.join("docs"))?;
    std::fs::write(src.join("docs/a.txt"), b"first")?;
    let request = json!({"op":"migration","peer":b.id.to_string(),"path":"docs"});
    assert!(a.command(request.clone()).await.is_err());
    b.command(json!({"op":"share","peer":a.id.to_string(),"path":src}))
        .await?;
    let review = a.command(request.clone()).await?;
    assert_eq!(review["required"], 10);
    let mut commit = request.clone();
    commit["confirm"] = json!(true);
    commit["digest"] = review["digest"].clone();
    std::fs::write(src.join("docs/b.txt"), b"second")?;
    assert!(a.command(commit.clone()).await.is_err());
    assert!(a.queue.snapshot().is_empty());
    commit["digest"] = a.command(request).await?["digest"].clone();
    let ok = a.command(commit).await?;
    assert_eq!(ok["count"], 2);
    timeout(Duration::from_secs(10), async {
        while a
            .queue
            .snapshot()
            .iter()
            .any(|j| j.status != jobs::Status::Done)
        {
            sleep(Duration::from_millis(25)).await;
        }
    })
    .await?;
    assert_eq!(
        a.command(json!({"op":"migrationStatus"})).await?[0]["done"],
        2
    );
    let dest = a
        .home
        .join("inbox")
        .join(b.id.to_string())
        .join(format!("Aktarim-{}", ok["batch"]));
    for name in ["docs/a.txt", "docs/b.txt"] {
        assert_eq!(
            std::fs::read(src.join(name))?,
            std::fs::read(dest.join(name))?
        );
    }
    for n in [a, b] {
        n.endpoint().close().await;
        n.store.shutdown().await?;
    }
    Ok(())
}
