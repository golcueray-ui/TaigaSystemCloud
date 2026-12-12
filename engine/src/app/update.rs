//! Offline release verification. No network access or installer invocation.
use super::*;
use serde::Deserialize;
use std::{fs::File, io::Read, path::Path};

const PIN: Option<&str> = option_env!("TAIGA_RELEASE_PUBLIC_KEY");
pub(super) fn configured() -> bool {
    PIN.and_then(|s| s.parse::<EndpointId>().ok()).is_some()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    product: String,
    version: String,
    platform: String,
    arch: String,
    bytes: u64,
    blake3: String,
    changes: String,
}
fn verify(key: EndpointId, manifest: &[u8], signature: &[u8], package: &Path) -> Result<Value> {
    ensure!(manifest.len() <= 16384, "Manifest çok büyük");
    let sig = iroh::Signature::from_bytes(signature.try_into()?);
    key.verify(manifest, &sig).context("İmza reddedildi")?;
    let m: Manifest = serde_json::from_slice(manifest)?;
    ensure!(
        m.product == "TaigaSystemCloud"
            && m.platform == std::env::consts::OS
            && m.arch == std::env::consts::ARCH,
        "Uyumsuz hedef"
    );
    let current = semver::Version::parse(concat!(env!("CARGO_PKG_VERSION"), "-dev"))?;
    let next = semver::Version::parse(&m.version)?;
    ensure!(
        next.cmp_precedence(&current).is_gt() && next.pre.is_empty(),
        "Eski veya kararsız sürüm"
    );
    let expected = blake3::Hash::from_hex(&m.blake3)?;
    ensure!(
        m.bytes > 0 && std::fs::symlink_metadata(package)?.is_file(),
        "Geçersiz paket"
    );
    let file = File::open(package)?;
    ensure!(file.metadata()?.len() == m.bytes, "Paket boyutu yanlış");
    ensure!(
        blake3::Hasher::new().update_reader(file)?.finalize() == expected,
        "Paket özeti uyuşmuyor"
    );
    Ok(json!({"version":m.version,"changes":m.changes}))
}
fn bounded(path: &str, limit: u64) -> Result<Vec<u8>> {
    let mut data = vec![];
    File::open(path)?.take(limit + 1).read_to_end(&mut data)?;
    ensure!(data.len() as u64 <= limit, "Dosya çok büyük");
    Ok(data)
}
pub(super) fn check(msg: &Value) -> Result<Value> {
    let key: EndpointId = PIN.context("Yayın anahtarı yapılandırılmadı")?.parse()?;
    verify(
        key,
        &bounded(field(msg, "manifest")?, 16384)?,
        &bounded(field(msg, "signature")?, 64)?,
        Path::new(field(msg, "package")?),
    )
}

#[test]
fn signed_release() -> Result<()> {
    let secret = iroh::SecretKey::generate();
    let key = secret.public();
    let tmp = tempfile::tempdir()?;
    let path = tmp.path().join("fixture.txt");
    std::fs::write(&path, b"test")?;
    let mut data = json!({"product":"TaigaSystemCloud","platform":std::env::consts::OS,"arch":std::env::consts::ARCH,
        "version":"1.0.0","bytes":4,"blake3":blake3::hash(b"test").to_hex().to_string(),"changes":"fixture"});
    let msg = serde_json::to_vec(&data)?;
    let sig = secret.sign(&msg).to_bytes();
    verify(key, &msg, &sig, &path)?;
    assert!(verify(key, &msg, &[0; 64], &path).is_err());
    assert!(verify(iroh::SecretKey::generate().public(), &msg, &sig, &path).is_err());
    data["version"] = json!("0.1.0");
    let old = serde_json::to_vec(&data)?;
    assert!(verify(key, &old, &secret.sign(&old).to_bytes(), &path).is_err());
    data["version"] = json!("1.0.0");
    data["arch"] = json!("other");
    let wrong = serde_json::to_vec(&data)?;
    assert!(verify(key, &wrong, &secret.sign(&wrong).to_bytes(), &path).is_err());
    std::fs::write(&path, b"evil")?;
    assert!(verify(key, &msg, &sig, &path).is_err());
    Ok(())
}
