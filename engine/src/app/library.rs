//! Writes are restricted to a managed workspace. Normal disk shares stay read-only.
mod archive;
use super::*;
use cap_std::fs::OpenOptions;
use std::{
    fs,
    io::{Read, Write},
};

fn parent(root: &Dir, path: &str) -> Result<(Dir, String)> {
    ensure!(!path.starts_with('/'), "Mutlak yol kabul edilmez");
    ensure!(!path.contains("//"), "Boş yol bileşeni");
    let (prefix, name) = path.rsplit_once('/').unwrap_or(("", path));
    files::filename(name)?;
    let dir = if prefix.is_empty() {
        root.try_clone()?
    } else {
        root.open_dir(files::relative(root, prefix)?)?
    };
    Ok((dir, name.to_owned()))
}
fn digest(dir: &Dir, path: &str) -> Result<blake3::Hash> {
    let p = files::relative(dir, path)?;
    ensure!(dir.symlink_metadata(&p)?.is_file(), "Dosya gerekli");
    Ok(blake3::Hasher::new()
        .update_reader(dir.open(p)?)?
        .finalize())
}
// The destination must not be replaced even when created by another process
// between validation and publication.
#[cfg(any(target_os = "linux", target_os = "android"))]
fn publish(from: &Dir, x: &str, to: &Dir, y: &str) -> Result<()> {
    rustix::fs::renameat_with(from, x, to, y, rustix::fs::RenameFlags::NOREPLACE)?;
    Ok(())
}
#[cfg(windows)]
fn publish(from: &Dir, x: &str, to: &Dir, y: &str) -> Result<()> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{GetFinalPathNameByHandleW, MoveFileExW};
    fn path(dir: &Dir, name: &str) -> Result<Vec<u16>> {
        files::filename(name)?;
        let mut buf = vec![0u16; 32768];
        // The directory handle stays live for the duration of both API calls.
        let n = unsafe {
            GetFinalPathNameByHandleW(dir.as_raw_handle(), buf.as_mut_ptr(), buf.len() as u32, 0)
        } as usize;
        ensure!(n > 0 && n < buf.len(), "Windows klasör yolu alınamadı");
        buf.truncate(n);
        buf.push(92);
        buf.extend(name.encode_utf16());
        buf.push(0);
        Ok(buf)
    }
    let src = path(from, x)?;
    let dest = path(to, y)?;
    // No REPLACE_EXISTING and no cross-volume copy/delete fallback.
    if unsafe { MoveFileExW(src.as_ptr(), dest.as_ptr(), 0) } == 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    Ok(())
}
#[cfg(not(any(target_os = "linux", target_os = "android", windows)))]
fn publish(_: &Dir, _: &str, _: &Dir, _: &str) -> Result<()> {
    bail!("Bu sistemde atomik taşıma desteklenmiyor")
}

fn relocate(from: &Dir, src: &str, to: &Dir, dest: &str) -> Result<()> {
    let (a, x) = parent(from, src)?;
    let (b, y) = parent(to, dest)?;
    let p = files::relative(&a, &x)?;
    let meta = a.symlink_metadata(p)?;
    ensure!(meta.is_file() || meta.is_dir(), "Dosya veya klasör gerekli");
    publish(&a, &x, &b, &y)
}

fn copy_contents(from: &Dir, name: &str, to: &Dir, out: &str, depth: u32) -> Result<()> {
    ensure!(depth < 64, "Klasör ağacı çok derin");
    let path = files::relative(from, name)?;
    let meta = from.symlink_metadata(&path)?;
    if meta.is_dir() {
        let input = from.open_dir(path)?;
        to.create_dir(out)?;
        let output = to.open_dir(out)?;
        for entry in input.entries()? {
            let name = entry?
                .file_name()
                .into_string()
                .map_err(|_| anyhow::anyhow!("Ad okunamadı"))?;
            copy_contents(&input, &name, &output, &name, depth + 1)?;
        }
    } else {
        ensure!(meta.is_file(), "Desteklenmeyen dosya");
        let mut input = from.open(path)?;
        let mut output = to.open_with(out, OpenOptions::new().create_new(true).write(true))?;
        let count = std::io::copy(&mut input, &mut output)?;
        output.sync_all()?;
        drop(output);
        ensure!(
            count == meta.len() && digest(from, name)? == digest(to, out)?,
            "Kopya doğrulanamadı"
        );
    }
    Ok(())
}

fn copy_entry(root: &Dir, path: &str, target: &str) -> Result<()> {
    use chacha20poly1305::aead::{OsRng, rand_core::RngCore};
    let (src, name) = parent(root, path)?;
    let (dst, dest) = parent(root, target)?;
    ensure!(
        !target
            .to_lowercase()
            .starts_with(&format!("{}/", path.to_lowercase())),
        "Klasör kendisine kopyalanamaz"
    );
    let mut bytes = [0u8; 16];
    OsRng
        .try_fill_bytes(&mut bytes)
        .map_err(|_| anyhow::anyhow!("Geçici ad üretilemedi"))?;
    // Sibling staging avoids recursing into the new directory during a copy.
    let stage = format!(".taiga-{}", data_encoding::HEXLOWER.encode(&bytes));
    src.create_dir(&stage)?;
    let scratch = src.open_dir(&stage)?;
    let result = copy_contents(&src, &name, &scratch, "content", 0)
        .and_then(|()| publish(&scratch, "content", &dst, &dest));
    drop(scratch);
    // Only the private, randomly named staging area may be removed.
    src.remove_dir_all(stage)?;
    result
}
fn edit(root: &Dir, trash: &Dir, req: &Value) -> Result<Value> {
    let path = field(req, "path")?;
    let (dir, name) = parent(root, path)?;
    let action = field(req, "action")?;
    match action {
        "mkdir" => dir.create_dir(name)?,
        "create" => {
            let mut f = dir.open_with(name, OpenOptions::new().write(true).create_new(true))?;
            f.write_all(req["text"].as_str().unwrap_or_default().as_bytes())?;
            f.sync_all()?;
        }
        "copy" => copy_entry(root, path, field(req, "dest")?)?,
        "move" => relocate(root, path, root, field(req, "dest")?)?,
        "trash" => {
            ensure!(req["confirm"] == true, "Silme onayı gerekli");
            let stored = format!("{}-{}", jobs::now(), name);
            relocate(root, path, trash, &stored)?;
            return Ok(json!(stored));
        }
        "restore" => relocate(trash, path, root, field(req, "dest")?)?,
        "trashList" => return files::list(trash, ""),
        _ => bail!("İşlem desteklenmiyor"),
    }
    Ok(Value::Null)
}

pub(super) fn preview(root: &Dir, path: &str) -> Result<Value> {
    let p = files::relative(root, path)?;
    let meta = root.symlink_metadata(&p)?;
    ensure!(
        meta.is_file() && meta.len() <= 700_000,
        "Önizleme boyutu uygun değil"
    );
    let mut data = vec![];
    root.open(p)?.take(700_001).read_to_end(&mut data)?;
    ensure!(data.len() <= 700_000, "Dosya değişti");
    if data.starts_with(b"\x89PNG\r\n\x1a\n") || data.starts_with(b"\xff\xd8\xff") {
        return Ok(json!({"image":data_encoding::BASE64.encode(&data)}));
    }
    Ok(json!({"text":String::from_utf8(data)?}))
}

impl Node {
    // Keep an independently verified version even if merging is refused.
    // Only the exact previously applied hash may be moved out of the way.
    pub(super) fn apply_version(
        &self,
        j: &jobs::Job,
        hash: &str,
        target: &str,
        previous: Option<&str>,
    ) -> Result<()> {
        let _guard = self.edits.lock().unwrap();
        ensure!(j.source == "mirrorGet", "Sürüm gerekli");
        j.peer.parse::<EndpointId>()?;
        let versions = self.area("mirrors")?;
        let relative = format!("{}/{}", j.peer, j.id);
        let src = versions.open_dir(files::relative(&versions, &relative)?)?;
        ensure!(
            digest(&src, &j.name)?.to_hex().as_str() == hash,
            "Kayıtlı sürüm bozuk"
        );
        let mut dst = self.area("workspace")?;
        let mut parts = target.split('/').peekable();
        let name = loop {
            let part = parts.next().context("Geçersiz dosya")?;
            files::filename(part)?;
            if parts.peek().is_none() {
                break part;
            }
            if let Err(e) = dst.create_dir(part)
                && e.kind() != std::io::ErrorKind::AlreadyExists
            {
                return Err(e.into());
            }
            dst = dst.open_dir(files::relative(&dst, part)?)?;
        };
        let replacing = match dst.symlink_metadata(name) {
            Ok(meta) => {
                ensure!(meta.is_file(), "Hedef bir klasör");
                let current = digest(&dst, name)?;
                if current.to_hex().as_str() == hash {
                    return Ok(());
                }
                ensure!(
                    Some(current.to_hex().as_str()) == previous,
                    "Çakışma. Yerel dosya korundu, uzak sürümü farklı adla kaydedin."
                );
                true
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => false,
            Err(e) => return Err(e.into()),
        };
        let stage = self.area("merge-stage")?;
        use chacha20poly1305::aead::{OsRng, rand_core::RngCore};
        let mut unique = [0; 16];
        OsRng
            .try_fill_bytes(&mut unique)
            .map_err(|_| anyhow::anyhow!("Geçici ad üretilemedi"))?;
        let temp = data_encoding::HEXLOWER.encode(&unique);
        copy_contents(&src, &j.name, &stage, &temp, 0)?;
        let trash = self.area("trash")?;
        let old = format!("{}-{}-{}", jobs::now(), j.id, name);
        let publish_result = (|| -> Result<()> {
            ensure!(
                digest(&stage, &temp)?.to_hex().as_str() == hash,
                "Sürüm değişti"
            );
            if replacing {
                publish(&dst, name, &trash, &old)?;
            }
            if let Err(e) = publish(&stage, &temp, &dst, name) {
                if replacing {
                    publish(&trash, &old, &dst, name).context("Önceki sürüm çöp kutusunda")?;
                }
                return Err(e);
            }
            Ok(())
        })();
        if publish_result.is_err() {
            let _ = stage.remove_file(temp);
        }
        publish_result
    }

    pub(super) async fn walk(
        &self,
        id: Option<EndpointId>,
        path: &str,
        needle: &str,
        limit: usize,
    ) -> Result<Vec<Value>> {
        let mut pending = vec![path.to_string()];
        let mut results = Vec::new();
        let mut visited = 0;
        let local = self.area("workspace")?;
        let mut epoch = Value::Null;
        while let Some(folder) = pending.pop() {
            visited += 1;
            ensure!(
                folder.len() <= 2048 && visited <= 256,
                "Tarama çok geniş. Alt klasör seçin."
            );
            let rows = if let Some(id) = id {
                let (_, mut page) = self
                    .trusted(id, json!({"op":"browse","path":folder,"epoch":epoch}), WAIT)
                    .await?;
                ensure!(
                    field(&page, "epoch")?.len() == 32
                        && (epoch.is_null() || page["epoch"] == epoch),
                    "Paylaşım değişti"
                );
                epoch = page["epoch"].take();
                page["rows"].take()
            } else {
                files::list(&local, &folder)?
            };
            for item in rows.as_array().context("Geçersiz liste")? {
                let name = field(item, "name")?;
                files::filename(name)?;
                let file = if folder.is_empty() {
                    name.to_string()
                } else {
                    format!("{folder}/{name}")
                };
                if item["folder"] == true {
                    ensure!(pending.len() < 256, "Klasör sınırı");
                    pending.push(file);
                } else if name.to_lowercase().contains(needle) {
                    ensure!(results.len() < limit, "Çok fazla sonuç. Aramayı daraltın.");
                    results.push(json!({"path":file,"bytes":item["bytes"],"epoch":epoch,"modified":item["modified"]}));
                }
            }
        }
        Ok(results)
    }
    pub(super) fn area(&self, path: &str) -> Result<Dir> {
        let base = self.home.join(path);
        fs::create_dir_all(&base)?;
        ensure!(base.canonicalize()?.starts_with(&self.home), "Alan dışında");
        Ok(Dir::open_ambient_dir(base, cap_std::ambient_authority())?)
    }
    pub(super) fn local_file(&self, req: &Value) -> Result<Value> {
        let _guard = self.edits.lock().unwrap();
        let root = match req["area"].as_str().unwrap_or("workspace") {
            "workspace" => self.area("workspace")?,
            "mirrors" => self.area("mirrors")?,
            "inbox" => self.area("inbox")?,
            _ => bail!("Geçersiz alan"),
        };
        match field(req, "action")? {
            "zip" | "unzip" if req["area"] == "workspace" => {
                archive::process(&root, &self.home, req)
            }
            "list" => files::list(&root, field(req, "path")?),
            "chunk" | "export" => {
                use std::io::{Seek, SeekFrom};
                let name = field(req, "path")?;
                let path = files::relative(&root, name)?;
                let mut src = root.open(path)?;
                let meta = src.metadata()?;
                ensure!(meta.is_file(), "Dosya seçin");
                if req["action"] == "chunk" {
                    let offset = req["offset"].as_u64().context("Konum eksik")?;
                    ensure!(offset <= meta.len(), "Dosya değişti");
                    src.seek(SeekFrom::Start(offset))?;
                    let mut bytes = Vec::new();
                    src.take(256 * 1024).read_to_end(&mut bytes)?;
                    ensure!(!bytes.is_empty() || offset == meta.len(), "Dosya kısaldı");
                    return Ok(
                        json!({"data":data_encoding::BASE64.encode(&bytes),"bytes":meta.len()}),
                    );
                }
                let dst = fs::canonicalize(field(req, "directory")?)?;
                ensure!(
                    dst.is_dir() && !dst.starts_with(&self.home),
                    "Harici klasör gerekli"
                );
                let mut tmp = tempfile::NamedTempFile::new_in(&dst)?;
                let n = std::io::copy(&mut src, &mut tmp)?;
                tmp.as_file().sync_all()?;
                let hash = blake3::Hasher::new()
                    .update_reader(tmp.reopen()?)?
                    .finalize();
                ensure!(
                    meta.len() == n && hash == digest(&root, name)?,
                    "Dışa aktarma doğrulanamadı"
                );
                tmp.persist_noclobber(dst.join(name.rsplit('/').next().context("Ad yok")?))?;
                Ok(json!({"bytes":n,"hash":hash.to_hex().to_string()}))
            }
            "range" => media::range(&root, field(req, "path")?, req, "local"),
            "preview" => preview(&root, field(req, "path")?),
            "import" => {
                ensure!(req["area"] == "workspace", "Çalışma klasörü gerekli");
                let path = fs::canonicalize(field(req, "source")?)?;
                ensure!(
                    !path.starts_with(&self.home) && path.is_file(),
                    "Dosya uygun değil"
                );
                let name = path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .context("Ad yok")?;
                files::filename(name)?;
                let mut input = fs::File::open(&path)?;
                // Keep partial and unverified bytes outside the shared workspace.
                let temp = tempfile::tempdir_in(&self.home)?;
                let stage = Dir::open_ambient_dir(temp.path(), cap_std::ambient_authority())?;
                let mut out =
                    stage.open_with("data", OpenOptions::new().create_new(true).write(true))?;
                std::io::copy(&mut input, &mut out)?;
                out.sync_all()?;
                drop(out);
                ensure!(
                    digest(&stage, "data")?
                        == blake3::Hasher::new()
                            .update_reader(fs::File::open(&path)?)?
                            .finalize(),
                    "Kopya doğrulanamadı"
                );
                publish(&stage, "data", &root, name)?;
                Ok(json!(name))
            }
            _ => {
                ensure!(req["area"] == "workspace", "Salt okunur alan");
                edit(&root, &self.area("trash")?, req)
            }
        }
    }
    pub(super) fn remote_edit(&self, id: EndpointId, req: &Value) -> Result<Value> {
        let _guard = self.edits.lock().unwrap();
        ensure!(
            self.state
                .lock()
                .unwrap()
                .access
                .get(&id)
                .is_some_and(|a| a.edit),
            "Yazma izni yok"
        );
        ensure!(
            matches!(
                field(req, "action")?,
                "create" | "mkdir" | "copy" | "move" | "trash"
            ),
            "Yetki yok"
        );
        edit(&self.area("workspace")?, &self.area("trash")?, req)
    }
}

#[test]
fn edit_scope() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let temp = tempfile::tempdir()?;
    let root = Dir::open_ambient_dir(tmp.path(), cap_std::ambient_authority())?;
    let trash = Dir::open_ambient_dir(temp.path(), cap_std::ambient_authority())?;
    let run = |v| edit(&root, &trash, &v);
    run(json!({"action":"create","path":"doc","text":"Taiga"}))?;
    run(json!({"action":"copy","path":"doc","dest":"safe"}))?;
    assert!(run(json!({"action":"move","path":"doc","dest":"safe"})).is_err());
    assert!(run(json!({"action":"move","path":"doc","dest":"../escape"})).is_err());
    assert!(run(json!({"action":"trash","path":"doc"})).is_err());
    let stored = run(json!({"action":"trash","path":"doc","confirm":true}))?;
    run(json!({"action":"restore","path":stored,"dest":"doc"}))?;
    assert_eq!(preview(&root, "doc")?["text"], "Taiga");
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn folder_and_export() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let a = super::tests::device(tmp.path().join("a")).await?;
    let b = super::tests::device(tmp.path().join("b")).await?;
    a.remember(b.id)?;
    b.remember(a.id)?;
    a.hint(b.id, b.address());
    let file = tmp.path().join("import.txt");
    fs::write(&file, "ilk")?;
    let request = json!({"area":"workspace","action":"import","source":file});
    a.local_file(&request)?;
    fs::write(&file, "ikinci")?;
    assert!(a.local_file(&request).is_err());
    assert_eq!(
        fs::read_to_string(a.home.join("workspace/import.txt"))?,
        "ilk"
    );
    let share = tmp.path().join("source");
    fs::create_dir_all(share.join("d/sub"))?;
    fs::write(share.join("d/sub/file.txt"), "taiga")?;
    fs::write(share.join("d/file.txt"), "labs")?;
    fs::write(share.join("d/TaigaLabs-Recovery.key"), "excluded")?;
    b.command(json!({"op":"share","peer":a.id.to_string(),"path":share}))
        .await?;
    assert_eq!(a.walk(Some(b.id), "", "file", 50).await?.len(), 2);
    assert_eq!(
        a.command(json!({"op":"tree","peer":b.id.to_string(),"path":"d"}))
            .await?,
        2
    );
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
    let mut req = json!({"area":"inbox","path":format!("{}/d/sub/file.txt",b.id),"action":"chunk","offset":0,"directory":tmp.path()});
    assert_eq!(a.local_file(&req)?["bytes"], 5);
    req["action"] = json!("export");
    a.local_file(&req)?;
    assert!(a.local_file(&req).is_err());
    assert_eq!(fs::read_to_string(tmp.path().join("file.txt"))?, "taiga");
    for n in [a, b] {
        n.endpoint().close().await;
        n.store.shutdown().await?;
    }
    Ok(())
}

#[test]
fn directory_transactions() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let dir = Dir::open_ambient_dir(tmp.path(), cap_std::ambient_authority())?;
    dir.create_dir("trash")?;
    let trash = dir.open_dir("trash")?;
    let run = |v| edit(&dir, &trash, &v);
    dir.create_dir_all("docs/empty")?;
    dir.write("docs/data", "bir")?;
    run(json!({"action":"copy","path":"docs","dest":"copy"}))?;
    assert!(dir.open_dir("copy/empty").is_ok());
    assert_eq!(dir.read_to_string("copy/data")?, "bir");
    assert!(run(json!({"action":"copy","path":"docs","dest":"docs/inside"})).is_err());
    assert!(run(json!({"action":"move","path":"docs","dest":"copy"})).is_err());
    run(json!({"action":"move","path":"docs","dest":"new"}))?;
    let deleted = run(json!({"action":"trash","path":"new","confirm":true}))?;
    run(json!({"action":"restore","path":deleted,"dest":"restored"}))?;
    assert_eq!(dir.read_to_string("restored/data")?, "bir");
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(tmp.path(), tmp.path().join("copy/link"))?;
        assert!(run(json!({"action":"copy","path":"copy","dest":"blocked"})).is_err());
        assert!(!dir.exists("blocked"));
    }
    Ok(())
}

#[cfg(any(test, target_os = "android"))]
impl Node {
    // A single private scratch file. Recover only this owned name after process death.
    pub(crate) fn cleanup_saf(&self) -> Result<()> {
        let _guard = self
            .edits
            .try_lock()
            .map_err(|_| anyhow::anyhow!("Dosya işlemi sürüyor"))?;
        let stage = self.area("saf-staging")?;
        match stage.remove_file("pending") {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.into()),
        }
    }
    pub(crate) fn import_saf(
        &self,
        mut input: fs::File,
        name: &str,
        expected: Option<u64>,
    ) -> Result<()> {
        let _guard = self
            .edits
            .try_lock()
            .map_err(|_| anyhow::anyhow!("Dosya işlemi sürüyor"))?;
        files::filename(name)?;
        ensure!(
            self.viewer().is_none() && self.state.lock().unwrap().visible,
            "Ön planda seçin"
        );
        let metadata = input.metadata()?;
        let size = if metadata.is_file() {
            ensure!(
                expected.is_none_or(|n| n == metadata.len()),
                "Boyut değişti"
            );
            metadata.len()
        } else {
            expected.context("Sağlayıcı dosya boyutu bildirmedi")?
        };
        ensure!(size <= fs2::available_space(&self.home)?, "Alan yetersiz");
        let root = self.area("workspace")?;
        let stage = self.area("saf-staging")?;
        let mut output =
            stage.open_with("pending", OpenOptions::new().write(true).create_new(true))?;
        let write = (move || -> Result<blake3::Hash> {
            let mut buf = [0u8; 65536];
            let mut hasher = blake3::Hasher::new();
            let mut left = size;
            loop {
                let count = input.read(&mut buf)?;
                if count == 0 {
                    break;
                }
                left = left.checked_sub(count as u64).context("Kaynak büyüdü")?;
                hasher.update(&buf[..count]);
                output.write_all(&buf[..count])?;
            }
            ensure!(left == 0, "Eksik kopya");
            if metadata.is_file() {
                let after = input.metadata()?;
                ensure!(
                    metadata.len() == after.len() && metadata.modified()? == after.modified()?,
                    "Kaynak değişti"
                );
            }
            output.sync_all()?;
            Ok(hasher.finalize())
        })();
        let result = write.and_then(|hash| {
            ensure!(digest(&stage, "pending")? == hash, "Kopya doğrulanamadı");
            ensure!(
                self.state.lock().unwrap().visible && self.viewer().is_none(),
                "Uygulama gizlendi"
            );
            publish(&stage, "pending", &root, name)
        });
        if result.is_err() {
            let _ = stage.remove_file("pending");
        }
        result
    }
}

#[cfg(test)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn saf_publication() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let n = super::tests::device(dir.path().join("local")).await?;
    let src = dir.path().join("source");
    fs::write(&src, vec![7; 65539])?;
    let copy = |name: &str, len| n.import_saf(fs::File::open(&src).unwrap(), name, len);
    assert!(copy("../x", None).is_err());
    assert!(copy("x", Some(13)).is_err());
    n.cleanup_saf()?;
    let pending = n.home.join("saf-staging/pending");
    fs::write(&pending, b"interrupted")?;
    n.cleanup_saf()?;
    assert!(!pending.exists());
    copy("bir.txt", Some(65539))?;
    fs::write(&src, b"yeni")?;
    assert!(copy("bir.txt", None).is_err());
    assert_eq!(fs::read(n.home.join("workspace/bir.txt"))?, vec![7; 65539]);
    assert!(!pending.exists());
    n.endpoint().close().await;
    n.store.shutdown().await?;
    Ok(())
}
