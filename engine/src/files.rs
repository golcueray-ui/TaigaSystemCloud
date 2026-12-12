//! Each outgoing request gets a private, single-content provider.
//! Never expose the receiver cache over the network.
use anyhow::{Context, Result, bail, ensure};
use cap_std::fs::Dir;
use futures_util::StreamExt;
use iroh::{endpoint::Connection, protocol::ProtocolHandler};
use iroh_blobs::{BlobsProtocol, Hash, api::remote::GetProgressItem, store::fs::FsStore};
use serde_json::{Value, json};
use std::{
    fs::File,
    path::{Path, PathBuf},
    time::Duration,
};
use tokio::time::timeout;
use tokio_util::io::ReaderStream;

pub fn filename(name: &str) -> Result<()> {
    ensure!(
        !name.is_empty()
            && !name.eq_ignore_ascii_case("TaigaLabs-Recovery.key")
            && !name.eq_ignore_ascii_case("TaigaLabs-Recovery.txt")
            && !name.ends_with(['.', ' '])
            && !name
                .chars()
                .any(|c| c.is_control() || "/\\:*?<>|\"".contains(c)),
        "Geçersiz ad"
    );
    let base = name.split('.').next().unwrap().trim().to_ascii_uppercase();
    ensure!(
        !matches!(
            base.as_str(),
            "AUX" | "PRN" | "NUL" | "CON" | "CONIN$" | "CONOUT$"
        ) && !((base.starts_with("COM") || base.starts_with("LPT")) && base.chars().count() == 4),
        "Aygıt adı"
    );
    Ok(())
}

pub(crate) fn relative(root: &Dir, path: &str) -> Result<PathBuf> {
    let mut relative = PathBuf::new();
    if !path.is_empty() {
        for part in path.split('/') {
            filename(part)?;
            relative.push(part);
            let metadata = root.symlink_metadata(&relative)?;
            #[cfg(windows)]
            {
                use cap_std::fs::MetadataExt;
                ensure!(metadata.file_attributes() & 0x400 == 0, "Reparse noktası");
            }
            ensure!(!metadata.is_symlink(), "Bağlantı reddedildi");
        }
    }
    Ok(relative)
}

pub struct Share {
    pub dir: Dir,
    pub only: Option<String>,
}
impl Share {
    pub fn list(&self, path: &str) -> Result<Value> {
        if let Some(name) = &self.only {
            ensure!(path.is_empty(), "İzin yok");
            let meta = self.dir.symlink_metadata(name)?;
            ensure!(meta.is_file(), "Dosya yok");
            return Ok(json!([{"name":name,"folder":false,"bytes":meta.len()}]));
        }
        list(&self.dir, path)
    }
    pub fn check(&self, path: &str) -> Result<()> {
        ensure!(
            self.only.as_deref().is_none_or(|n| n == path),
            "Dosya yetkisi yok"
        );
        Ok(())
    }
}

pub fn list(root: &Dir, path: &str) -> Result<Value> {
    let dir = if path.is_empty() {
        root.try_clone()?
    } else {
        root.open_dir(relative(root, path)?)?
    };
    let mut rows = vec![];
    for entry in dir.entries()? {
        let entry = entry?;
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if filename(&name).is_err() {
            continue;
        }
        let meta = dir.symlink_metadata(&name)?;
        if !meta.is_file() && !meta.is_dir() {
            continue;
        }
        ensure!(rows.len() < 1024, "Klasör liste sınırı aşıldı");
        let modified = meta
            .modified()
            .ok()
            .and_then(|t| t.into_std().duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_nanos().to_string());
        rows.push(
            json!({"name":name,"folder":meta.is_dir(),"bytes":meta.len(),"modified":modified}),
        );
    }
    Ok(Value::Array(rows))
}

pub async fn provide(
    root: &Dir,
    path: &str,
    home: &Path,
    conn: Connection,
    mut tx: iroh::endpoint::SendStream,
) -> Result<()> {
    let source = relative(root, path)?;
    ensure!(root.metadata(&source)?.is_file(), "Dosya gerekli");
    let file = root.open(source)?.into_std();
    let before = file.metadata()?;
    ensure!(before.is_file(), "Dosya gerekli");
    let check = file.try_clone()?;
    let tmp = tempfile::tempdir_in(home)?;
    let store = FsStore::load(tmp.path()).await?;
    let stream = ReaderStream::new(tokio::fs::File::from_std(file));
    let tag = store.blobs().add_stream(stream).await.await?;
    let after = check.metadata()?;
    ensure!(
        before.len() == after.len() && before.modified()? == after.modified()?,
        "Kaynak değişti"
    );
    let modified = before
        .modified()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .map(|t| t.as_nanos().to_string());
    let meta = json!({"hash":tag.hash.to_hex(),"bytes":before.len(),"modified":modified});
    tx.write_all(&serde_json::to_vec(&meta)?).await?;
    tx.finish()?;
    let protocol = BlobsProtocol::new(&store, None);
    protocol.accept(conn).await?;
    store.shutdown().await?;
    Ok(())
}

pub async fn receive(
    store: &FsStore,
    conn: Connection,
    hash: Hash,
    bytes: u64,
    progress: impl Fn(u64),
) -> Result<()> {
    let have = store.remote().local(hash).await?.local_bytes().min(bytes);
    progress(have);
    let mut stream = std::pin::pin!(store.remote().fetch(conn, hash).stream());
    let result = async {
        while let Some(item) = timeout(Duration::from_secs(60), stream.next()).await? {
            match item {
                GetProgressItem::Progress(n) => progress(have.saturating_add(n).min(bytes)),
                GetProgressItem::Done(_) => {
                    return Ok(());
                }
                GetProgressItem::Error(err) => return Err(err.into()),
            }
        }
        bail!("Eksik aktarım")
    }
    .await;
    // Commit verified ranges on a connection error or timeout as well.
    store.sync_db().await?;
    result
}

pub async fn publish(store: &FsStore, hash: Hash, size: u64, dest: &Path) -> Result<()> {
    let dir = dest.parent().context("Hedef dizin yok")?;
    let scratch = tempfile::tempdir_in(dir)?;
    let stage = scratch.path().join("content");
    store.blobs().export(hash, &stage).await?;
    let verify = stage.clone();
    tokio::task::spawn_blocking(move || -> Result<()> {
        let mut f = File::open(&verify)?;
        let mut hasher = blake3::Hasher::new();
        let n = std::io::copy(&mut f, &mut hasher)?;
        ensure!(
            size == n && hasher.finalize().as_bytes() == hash.as_bytes(),
            "Bütünlük kontrolü başarısız"
        );
        drop(f);
        File::options().write(true).open(&verify)?.sync_all()?;
        Ok(())
    })
    .await??;
    // A cancelled validation task must never publish the file in the background.
    std::fs::hard_link(stage, dest)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scoped_listing() -> Result<()> {
        let temp = tempfile::tempdir()?;
        std::fs::write(temp.path().join("safe.txt"), "ok")?;
        let dir = Dir::open_ambient_dir(temp.path(), cap_std::ambient_authority())?;
        assert_eq!(list(&dir, "")?[0]["bytes"], 2);
        for bad in [
            "..", "a/../b", "/root", "C:stream", "CON.txt", "a\\b", ".", "foo.",
        ] {
            assert!(relative(&dir, bad).is_err());
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink("/", temp.path().join("link"))?;
            assert!(list(&dir, "link").is_err());
        }
        Ok(())
    }
}
