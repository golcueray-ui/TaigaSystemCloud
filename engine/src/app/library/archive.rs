//! ZIP only runs locally, never as a request from a remote peer.
use super::*;
use std::{collections::HashSet, io, path::Path};
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};
const MAX_ENTRIES: usize = 16384;

fn add(
    writer: &mut ZipWriter<fs::File>,
    root: &Dir,
    path: &str,
    name: &str,
    count: &mut usize,
) -> Result<()> {
    ensure!(
        *count < MAX_ENTRIES && name.split('/').count() <= 64,
        "Arşiv ağacı çok geniş"
    );
    *count += 1;
    let checked = files::relative(root, path)?;
    let meta = root.symlink_metadata(&checked)?;
    if meta.is_dir() {
        writer.add_directory(format!("{name}/"), SimpleFileOptions::default())?;
        for entry in root.open_dir(&checked)?.entries()? {
            let child = entry?
                .file_name()
                .into_string()
                .map_err(|_| anyhow::anyhow!("Desteklenmeyen ad"))?;
            add(
                writer,
                root,
                &format!("{path}/{child}"),
                &format!("{name}/{child}"),
                count,
            )?;
        }
    } else {
        ensure!(meta.is_file(), "Özel dosya reddedildi");
        writer.start_file(
            name,
            SimpleFileOptions::default().large_file(meta.len() >= u32::MAX as u64),
        )?;
        let mut input = root.open(&checked)?;
        let n = io::copy(&mut input, writer)?;
        ensure!(
            n == meta.len() && input.metadata()?.modified()? == meta.modified()?,
            "Kaynak değişti"
        );
    }
    Ok(())
}

fn safe_name(name: &str) -> Result<()> {
    ensure!(
        name.len() <= 4096 && name.split('/').count() <= 64,
        "Arşiv yolu çok uzun"
    );
    for part in name.split('/') {
        files::filename(part)?;
    }
    Ok(())
}
fn unpack(file: fs::File, root: &Dir, free: u64) -> Result<()> {
    let source_len = file.metadata()?.len();
    let mut archive = ZipArchive::new(file)?;
    ensure!(
        archive.len() <= MAX_ENTRIES && !archive.has_overlapping_entries()?,
        "Arşiv sınırı veya örtüşen veri"
    );
    let mut total = 0u64;
    let mut names = HashSet::new();
    for i in 0..archive.len() {
        let entry = archive.by_index_data(i)?;
        let name = entry.name()?;
        let clean = name.strip_suffix('/').unwrap_or(&name);
        safe_name(clean)?;
        ensure!(
            names.insert(clean.to_lowercase())
                && !entry.is_symlink()
                && !entry.encrypted()
                && entry.enclosed_name().is_some(),
            "Geçersiz, şifreli veya çakışan arşiv girdisi"
        );
        total = total.checked_add(entry.size()).context("Boyut taşması")?;
        ensure!(
            total <= free.saturating_sub(64 * 1024 * 1024)
                && total <= source_len.saturating_mul(500).max(64 * 1024 * 1024),
            "Yetersiz boş alan veya olağandışı genişleme"
        );
    }
    for i in 0..archive.len() {
        let mut file = archive.by_index(i)?;
        let name = file.name()?.into_owned();
        let clean = name.strip_suffix('/').unwrap_or(&name);
        safe_name(clean)?;
        if file.is_dir() {
            root.create_dir_all(clean)?;
            continue;
        }
        ensure!(file.is_file() && !file.is_symlink(), "Özel dosya açılamaz");
        if let Some((dir, _)) = clean.rsplit_once('/') {
            root.create_dir_all(dir)?;
        }
        let mut output = root.open_with(clean, OpenOptions::new().create_new(true).write(true))?;
        let size = file.size();
        // Read through EOF for CRC and reject expansion beyond declared length.
        ensure!(
            io::copy(&mut file.by_ref().take(size + 1), &mut output)? == size,
            "Arşiv boyutu uyuşmuyor"
        );
        output.sync_all()?;
    }
    Ok(())
}
pub(super) fn process(root: &Dir, home: &Path, req: &Value) -> Result<Value> {
    let path = field(req, "path")?;
    let name = path.rsplit('/').next().context("Ad yok")?;
    files::filename(name)?;
    let target = field(req, "dest")?;
    let (dest, leaf) = parent(root, target)?;
    let tmp = tempfile::tempdir_in(home)?;
    let stage = Dir::open_ambient_dir(tmp.path(), cap_std::ambient_authority())?;
    if req["action"] == "zip" {
        ensure!(
            leaf.to_lowercase().ends_with(".zip"),
            "ZIP uzantısı gerekli"
        );
        let f = fs::File::create_new(tmp.path().join("archive"))?;
        let mut writer = ZipWriter::new(f);
        add(&mut writer, root, path, name, &mut 0)?;
        writer.finish()?.sync_all()?;
        publish(&stage, "archive", &dest, &leaf)?;
    } else {
        let src = files::relative(root, path)?;
        ensure!(
            root.symlink_metadata(&src)?.is_file(),
            "Arşiv dosyası seçin"
        );
        stage.create_dir("items")?;
        unpack(
            root.open(src)?.into_std(),
            &stage.open_dir("items")?,
            fs2::available_space(home)?,
        )?;
        publish(&stage, "items", &dest, &leaf)?;
    }
    Ok(json!(true))
}

#[test]
fn archive_scope() -> Result<()> {
    let t = tempfile::tempdir()?;
    let root = Dir::open_ambient_dir(t.path(), cap_std::ambient_authority())?;
    root.create_dir_all("belge/empty")?;
    root.write("belge/ç.txt", "taiga")?;
    process(
        &root,
        t.path(),
        &json!({"action":"zip","path":"belge","dest":"a.zip"}),
    )?;
    let expand = json!({"action":"unzip","path":"a.zip","dest":"out"});
    process(&root, t.path(), &expand)?;
    assert_eq!(root.read_to_string("out/belge/ç.txt")?, "taiga");
    assert!(root.open_dir("out/belge/empty").is_ok());
    assert!(process(&root, t.path(), &expand).is_err());
    for bad in ["../escape", "a/../b", "/root", "x:y", "C:\\test", "dev/NUL"] {
        assert!(safe_name(bad).is_err());
    }
    let f = fs::File::create_new(t.path().join("bad.zip"))?;
    let mut w = ZipWriter::new(f);
    w.start_file("../escape", SimpleFileOptions::default())?;
    w.write_all(b"unsafe")?;
    w.finish()?;
    assert!(
        process(
            &root,
            t.path(),
            &json!({"action":"unzip","path":"bad.zip","dest":"absent"})
        )
        .is_err()
    );
    assert!(!root.exists("absent") && !root.exists("escape"));
    Ok(())
}
