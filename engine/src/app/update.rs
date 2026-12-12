//! Offline and explicitly requested peer verification. Never executes an installer.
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
fn inspect(key: EndpointId, manifest: &[u8], signature: &[u8]) -> Result<Manifest> {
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
    blake3::Hash::from_hex(&m.blake3)?;
    ensure!(m.bytes > 0, "Boş paket");
    Ok(m)
}
fn verify(key: EndpointId, manifest: &[u8], signature: &[u8], package: &Path) -> Result<Value> {
    let m = inspect(key, manifest, signature)?;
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

impl Node {
    // Request only signed metadata from an explicitly shared directory.
    async fn release_part(
        &self,
        peer: EndpointId,
        epoch: &str,
        path: &str,
        limit: u64,
    ) -> Result<Vec<u8>> {
        let mut req = json!({"op":"range","path":path,"offset":0,"count":0,"epoch":epoch});
        let (_, meta) = self.trusted(peer, req.clone(), WAIT).await?;
        let bytes = meta["bytes"].as_u64().context("Güncelleme bilgisi eksik")?;
        ensure!(
            bytes > 0 && bytes <= limit,
            "Güncelleme bilgisi boyutu geçersiz"
        );
        req["count"] = json!(bytes);
        req["stamp"] = json!(field(&meta, "stamp")?);
        let (_, part) = self.trusted(peer, req, WAIT).await?;
        ensure!(
            part["stamp"] == meta["stamp"] && part["bytes"] == bytes,
            "Kaynak değişti"
        );
        let data = field(&part, "data")?;
        ensure!(
            data.len() == data_encoding::BASE64.encode_len(bytes as usize),
            "Veri sınırı"
        );
        let raw = data_encoding::BASE64.decode(data.as_bytes())?;
        ensure!(raw.len() as u64 == bytes, "Eksik veri");
        Ok(raw)
    }
    pub(super) async fn peer_update(&self, peer: EndpointId, req: &Value) -> Result<Value> {
        let key: EndpointId = PIN.context("Yayın anahtarı yapılandırılmadı")?.parse()?;
        self.review_release(key, peer, req).await
    }
    async fn review_release(
        &self,
        key: EndpointId,
        peer: EndpointId,
        req: &Value,
    ) -> Result<Value> {
        let _slot = self.backups.try_acquire().context("Motor meşgul")?;
        let lease = self.lease(peer)?;
        ensure!(self.state.lock().unwrap().visible, "Ön plan gerekli");
        let epoch = self.share_id(peer, &Value::Null).await?;
        let raw = self
            .release_part(peer, &epoch, "taiga-release.json", 16384)
            .await?;
        let signature = self
            .release_part(peer, &epoch, "taiga-release.sig", 64)
            .await?;
        let m = inspect(key, &raw, &signature)?;
        let review = format!("{}:{}:{}", peer, epoch, blake3::hash(&raw));
        let hash = Hash::from_bytes(*blake3::Hash::from_hex(&m.blake3)?.as_bytes());
        let name = format!("Taiga-{}.bin", hash.to_hex());
        let state = self.state.lock().unwrap();
        ensure!(
            state.visible
                && !state.offline
                && !lease.is_cancelled()
                && !state.session.support(peer),
            "İzin sona erdi"
        );
        if req["confirm"] != true {
            return Ok(
                json!({"review":review,"version":m.version,"changes":m.changes,"bytes":m.bytes,"name":name}),
            );
        }
        ensure!(
            req["review"] == review,
            "İncelenen yayın değişti. Yeniden kontrol edin."
        );
        ensure!(
            fs2::available_space(&self.home)?
                >= m.bytes.checked_mul(2).context("Paket çok büyük")?,
            "Önbellek ve paket için yetersiz alan"
        );
        let job = self.queue.add_pinned(
            peer,
            "taiga-package.bin",
            "get",
            &name,
            Some(&epoch),
            Some((hash, m.bytes)),
        )?;
        Ok(json!({"job":job,"name":name}))
    }
}

#[cfg(test)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn peer_release() -> Result<()> {
    use std::fs;
    let tmp = tempfile::tempdir()?;
    let a = super::tests::device(tmp.path().join("a")).await?;
    let b = super::tests::device(tmp.path().join("b")).await?;
    a.remember(b.id)?;
    b.remember(a.id)?;
    a.hint(b.id, b.address());
    let folder = tmp.path().join("fixture");
    fs::create_dir(&folder)?;
    let secret = iroh::SecretKey::generate();
    let key = secret.public();
    let payload = b"Test only. Never an installer.";
    fs::write(folder.join("taiga-package.bin"), payload)?;
    let sign = |version: &str| -> Result<()> {
        let data = serde_json::to_vec(
            &json!({"product":"TaigaSystemCloud","platform":std::env::consts::OS,"arch":std::env::consts::ARCH,
            "version":version,"bytes":payload.len(),"blake3":blake3::hash(payload).to_hex().to_string(),"changes":"fixture"}),
        )?;
        fs::write(
            folder.join("taiga-release.sig"),
            secret.sign(&data).to_bytes(),
        )?;
        fs::write(folder.join("taiga-release.json"), data)?;
        Ok(())
    };
    sign("1.0.0")?;
    assert!(a.review_release(key, b.id, &Value::Null).await.is_err());
    b.command(json!({"op":"share","peer":a.id.to_string(),"path":folder}))
        .await?;
    assert!(
        a.review_release(iroh::SecretKey::generate().public(), b.id, &Value::Null)
            .await
            .is_err()
    );
    let mut review = a.review_release(key, b.id, &Value::Null).await?;
    review["confirm"] = json!(true);
    sign("1.0.1")?;
    assert!(a.review_release(key, b.id, &review).await.is_err());
    assert!(a.queue.snapshot().is_empty());
    let mut review = a.review_release(key, b.id, &Value::Null).await?;
    review["confirm"] = json!(true);
    let result = a.review_release(key, b.id, &review).await?;
    timeout(Duration::from_secs(8), async {
        while a.queue.snapshot()[0].status != jobs::Status::Done {
            sleep(Duration::from_millis(20)).await;
        }
    })
    .await?;
    let dest = a
        .home
        .join("inbox")
        .join(b.id.to_string())
        .join(field(&result, "name")?);
    assert_eq!(fs::read(&dest)?, payload);
    fs::remove_file(&dest)?;
    fs::write(folder.join("taiga-package.bin"), b"wrong bytes")?;
    a.review_release(key, b.id, &review).await?;
    timeout(Duration::from_secs(8), async {
        while a.queue.snapshot()[1].status != jobs::Status::Failed {
            sleep(Duration::from_millis(20)).await;
        }
    })
    .await?;
    assert!(!dest.exists());
    for n in [a, b] {
        n.endpoint().close().await;
        n.store.shutdown().await?;
    }
    Ok(())
}
