//! Portable single-file vault. The owner credential is never used for file encryption.
use super::*;
use chacha20poly1305::aead::{
    OsRng,
    rand_core::RngCore,
    stream::{DecryptorBE32, EncryptorBE32},
};
use std::{
    fs::{self, File},
    io::{Read, Write},
    path::Path,
};
use zeroize::Zeroizing;

const BLOCK: usize = 256 * 1024;
const MAGIC: &[u8; 8] = b"TAIGAV01";

fn seal(mut input: File, name: &str, pass: &str, out: &mut File) -> Result<String> {
    files::filename(name)?;
    ensure!(name.len() <= 1024, "Uzun ad");
    let before = input.metadata()?;
    ensure!(before.is_file(), "Dosya seçin");
    let mut random = [0; 51];
    OsRng
        .try_fill_bytes(&mut random)
        .map_err(|_| anyhow::anyhow!("Rastgele veri yok"))?;
    let cipher = crate::vault::cipher(pass, &random[..16])?;
    let mut stream = EncryptorBE32::from_aead(cipher, (&random[16..35]).into());
    out.write_all(MAGIC)?;
    out.write_all(&random[..35])?;
    let header = Zeroizing::new(serde_json::to_vec(&(name, before.len()))?);
    let encrypted = stream
        .encrypt_next(header.as_slice())
        .map_err(|_| anyhow::anyhow!("Başlık şifrelenemedi"))?;
    out.write_all(&u16::try_from(encrypted.len())?.to_be_bytes())?;
    out.write_all(&encrypted)?;
    let mut buf = Zeroizing::new(vec![0; BLOCK]);
    let mut left = before.len();
    while left >= BLOCK as u64 {
        input.read_exact(&mut buf)?;
        out.write_all(
            &stream
                .encrypt_next(buf.as_slice())
                .map_err(|_| anyhow::anyhow!("Şifreleme sınırı"))?,
        )?;
        left -= BLOCK as u64;
    }
    input.read_exact(&mut buf[..left as usize])?;
    out.write_all(
        &stream
            .encrypt_last(&buf[..left as usize])
            .map_err(|_| anyhow::anyhow!("Şifreleme hatası"))?,
    )?;
    ensure!(
        input.read(&mut buf[..1])? == 0 && before.modified()? == input.metadata()?.modified()?,
        "Kaynak değişti"
    );
    Ok(format!(
        "{}.taigavault",
        data_encoding::HEXLOWER.encode(&random[35..])
    ))
}

fn unseal(mut input: File, pass: &str, out: &mut File) -> Result<String> {
    let mut header = [0; 45];
    input.read_exact(&mut header)?;
    ensure!(&header[..8] == MAGIC, "Kasa biçimi");
    let cipher = crate::vault::cipher(pass, &header[8..24])?;
    let mut stream = DecryptorBE32::from_aead(cipher, (&header[24..43]).into());
    let len = u16::from_be_bytes(header[43..].try_into()?) as usize;
    ensure!((16..=4096).contains(&len), "Başlık sınırı");
    let mut buf = vec![0; BLOCK + 16];
    input.read_exact(&mut buf[..len])?;
    let plain = Zeroizing::new(
        stream
            .decrypt_next(&buf[..len])
            .map_err(|_| anyhow::anyhow!("Parola veya kasa geçersiz"))?,
    );
    let (name, mut left): (String, u64) = serde_json::from_slice(&plain)?;
    files::filename(&name)?;
    while left >= BLOCK as u64 {
        input.read_exact(&mut buf)?;
        let data = Zeroizing::new(
            stream
                .decrypt_next(buf.as_slice())
                .map_err(|_| anyhow::anyhow!("Blok bozuk"))?,
        );
        out.write_all(&data)?;
        left -= BLOCK as u64;
    }
    let last = &mut buf[..left as usize + 16];
    input.read_exact(last)?;
    let data = Zeroizing::new(
        stream
            .decrypt_last(&*last)
            .map_err(|_| anyhow::anyhow!("Son blok bozuk"))?,
    );
    ensure!(input.read(&mut buf[..1])? == 0, "Fazladan veri");
    out.write_all(&data)?;
    Ok(name)
}

fn process(home: &Path, mut req: Value) -> Result<Value> {
    let password = Zeroizing::new(match req["password"].take() {
        Value::String(s) => s,
        _ => bail!("Parola gerekli"),
    });
    ensure!(
        password.trim().chars().count() >= 16 && password.len() <= 512,
        "En az 16 karakter gerekli"
    );
    let src = fs::canonicalize(field(&req, "source")?)?;
    let dst = fs::canonicalize(field(&req, "directory")?)?;
    ensure!(
        src.is_file() && dst.is_dir() && !src.starts_with(home) && !dst.starts_with(home),
        "Harici dosya ve klasör seçin"
    );
    let mut tmp = tempfile::NamedTempFile::new_in(&dst)?;
    let input = File::open(&src)?;
    let name = match field(&req, "action")? {
        "seal" => seal(
            input,
            src.file_name()
                .and_then(|n| n.to_str())
                .context("Dosya adı")?,
            &password,
            tmp.as_file_mut(),
        )?,
        "open" if req["confirm"] == true => unseal(input, &password, tmp.as_file_mut())?,
        _ => bail!("Yerel onay gerekli"),
    };
    tmp.as_file().sync_all()?;
    tmp.persist_noclobber(dst.join(&name))?;
    Ok(json!(name))
}

impl Node {
    pub(super) async fn personal(&self, req: Value) -> Result<Value> {
        let _guard = self
            .backups
            .try_acquire()
            .context("Kasa veya yedek meşgul")?;
        let home = self.home.clone();
        tokio::task::spawn_blocking(move || process(&home, req)).await?
    }
}

#[test]
fn vault_stream() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("özel.txt");
    let out = dir.path().join("out");
    fs::create_dir(&out)?;
    let home = dir.path().join("home");
    fs::write(&path, vec![42; BLOCK * 2])?;
    let pass = iroh::SecretKey::generate().public().to_string();
    let mut req =
        json!({"password":pass,"directory":out,"action":"seal","source":path,"confirm":true});
    let name = process(&home, req.clone())?;
    let sealed = out.join(name.as_str().unwrap());
    let data = fs::read(&sealed)?;
    assert!(
        !data
            .windows("özel.txt".len())
            .any(|w| w == "özel.txt".as_bytes())
    );
    req["action"] = json!("open");
    req["source"] = json!(sealed);
    let mut wrong = req.clone();
    wrong["password"] = json!("not-the-vault-password");
    assert!(process(&home, wrong).is_err());
    fs::write(&sealed, &data[..data.len() - 1])?;
    assert!(process(&home, req.clone()).is_err());
    assert!(!out.join("özel.txt").exists());
    fs::write(&sealed, &data)?;
    process(&home, req.clone())?;
    assert!(process(&home, req).is_err());
    assert_eq!(fs::read(path)?, fs::read(out.join("özel.txt"))?);
    Ok(())
}
