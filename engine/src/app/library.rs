//! Writes are restricted to a managed workspace. Normal disk shares stay read-only.
use super::*;
use cap_std::fs::OpenOptions;
use std::{
    fs,
    io::{Read, Write},
};

fn parent(root: &Dir, path: &str) -> Result<(Dir, String)> {
    ensure!(!path.starts_with('/'), "Mutlak yol kabul edilmez");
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
fn relocate(from: &Dir, src: &str, to: &Dir, dest: &str) -> Result<()> {
    let (a, x) = parent(from, src)?;
    let (b, y) = parent(to, dest)?;
    let hash = digest(&a, &x)?;
    // Atomic create-if-absent; an unsupported hard link must leave the source alone.
    a.hard_link(&x, &b, &y)?;
    ensure!(
        hash == digest(&b, &y)? && hash == digest(&a, &x)?,
        "Dosya değişti, kaynak korundu"
    );
    a.remove_file(&x)?;
    Ok(())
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
        "copy" => {
            let (dst, dest) = parent(root, field(req, "dest")?)?;
            let hash = digest(&dir, &name)?;
            let mut reader = dir.open(name)?;
            let mut output =
                dst.open_with(&dest, OpenOptions::new().write(true).create_new(true))?;
            std::io::copy(&mut reader, &mut output)?;
            output.sync_all()?;
            ensure!(hash == digest(&dst, &dest)?, "Kopya doğrulanamadı");
        }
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
            "list" => files::list(&root, field(req, "path")?),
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
                let mut out =
                    root.open_with(name, OpenOptions::new().create_new(true).write(true))?;
                std::io::copy(&mut input, &mut out)?;
                out.sync_all()?;
                ensure!(
                    digest(&root, name)?
                        == blake3::Hasher::new()
                            .update_reader(fs::File::open(&path)?)?
                            .finalize(),
                    "Kopya doğrulanamadı"
                );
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
