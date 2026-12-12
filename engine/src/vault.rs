//! CLI-only encrypted device storage. Platform key wrapping belongs outside the transport.
use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::{
    XChaCha20Poly1305, XNonce,
    aead::{Aead, KeyInit, OsRng, rand_core::RngCore},
};

use anyhow::{Context, Result, ensure};
use iroh::{EndpointId, SecretKey};
use std::{
    collections::BTreeSet,
    fs::{self, File},
    io::{Read, Write},
    path::Path,
};
use tempfile::NamedTempFile;
use zeroize::Zeroizing;

const VERSION: &[u8; 4] = b"TSC1";
const MAX_BYTES: u64 = 1024 * 1024;

pub(crate) fn cipher(pass: &str, salt: &[u8]) -> Result<XChaCha20Poly1305> {
    let mut key = Zeroizing::new([0u8; 32]);
    let params = Params::new(65536, 3, 1, Some(32)).expect("fixed Argon2id parameters");
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(pass.as_bytes(), salt, &mut *key)
        .map_err(|_| anyhow::anyhow!("Anahtar türetilemedi"))?;
    Ok(XChaCha20Poly1305::new((&*key).into()))
}

pub struct Vault {
    pub key: SecretKey,
    pub owner: Option<[String; 2]>,
    pub support: BTreeSet<EndpointId>,
    pub peers: BTreeSet<EndpointId>,
}

impl Vault {
    pub fn create() -> Self {
        Self {
            key: SecretKey::generate(),
            owner: None,
            support: BTreeSet::new(),
            peers: BTreeSet::new(),
        }
    }

    pub fn load(path: &Path, pass: &str) -> Result<Self> {
        ensure!(fs::symlink_metadata(path)?.is_file(), "Geçersiz kasa yolu");
        let file = File::open(path)?;
        ensure!(file.metadata()?.len() <= MAX_BYTES, "Kasa çok büyük");
        let mut data = Vec::new();
        file.take(MAX_BYTES + 1).read_to_end(&mut data)?;
        ensure!(
            (56..=MAX_BYTES as usize).contains(&data.len()),
            "Kasa boyutu geçersiz"
        );
        let bytes = Zeroizing::new(
            cipher(pass, &data[..16])?
                .decrypt(XNonce::from_slice(&data[16..40]), &data[40..])
                .map_err(|_| anyhow::anyhow!("Parola veya kasa geçersiz"))?,
        );
        Self::decode(&bytes)
    }

    fn decode(data: &[u8]) -> Result<Self> {
        ensure!(data.len() >= 36, "Eksik kimlik");
        let key = SecretKey::from_bytes(data[4..36].try_into()?);
        let mut rows = &data[36..];
        let mut support = BTreeSet::new();
        let mut peers = BTreeSet::new();
        let (owner, width) = if data.starts_with(b"TSC2") {
            let mut read_hash = || -> Result<String> {
                let n = usize::from(*rows.first().context("Özet eksik")?);
                let hash = std::str::from_utf8(rows.get(1..=n).context("Eksik özet")?)?;
                ensure!(hash.starts_with("$argon2id$"), "Özet türü");
                rows = &rows[1 + n..];
                Ok(hash.to_owned())
            };
            (Some([read_hash()?, read_hash()?]), 33)
        } else {
            ensure!(data.starts_with(VERSION), "Kasa biçimi geçersiz");
            (None, 32)
        };
        ensure!(rows.len().is_multiple_of(width), "Eksik rol");
        for raw in rows.chunks_exact(width) {
            let id = EndpointId::from_bytes(raw[..32].try_into()?)?;
            if width == 33 {
                ensure!(raw[32] <= 1, "Geçersiz rol");
                if raw[32] == 1 {
                    support.insert(id);
                }
            }
            ensure!(id != key.public() && peers.insert(id), "Geçersiz eş");
        }
        Ok(Self {
            key,
            peers,
            owner,
            support,
        })
    }

    pub fn save(&self, path: &Path, pass: &str, new: bool) -> Result<()> {
        let dir = path.parent().context("Kasa dizini yok")?;
        let mut tmp = NamedTempFile::new_in(dir)?;
        let mut header = [0u8; 40];
        OsRng
            .try_fill_bytes(&mut header)
            .map_err(|_| anyhow::anyhow!("Rastgele veri alınamadı"))?;
        let mut bytes = Zeroizing::new(Vec::with_capacity(36 + self.peers.len() * 32));
        bytes.extend_from_slice(if self.owner.is_some() {
            b"TSC2"
        } else {
            VERSION
        });
        bytes.extend_from_slice(&*Zeroizing::new(self.key.to_bytes()));
        if let Some(pair) = &self.owner {
            for hash in pair {
                bytes.push(hash.len().try_into()?);
                bytes.extend_from_slice(hash.as_bytes());
            }
        }
        ensure!(
            self.support.is_empty() || self.owner.is_some(),
            "Yönetici gerekli"
        );
        for peer in &self.peers {
            bytes.extend_from_slice(peer.as_bytes());
            if self.owner.is_some() {
                bytes.push(self.support.contains(peer) as u8);
            }
        }
        let payload = cipher(pass, &header[..16])?
            .encrypt(XNonce::from_slice(&header[16..]), bytes.as_slice())
            .map_err(|_| anyhow::anyhow!("Şifreleme başarısız"))?;
        tmp.write_all(&header)?;
        tmp.write_all(&payload)?;
        ensure!(
            tmp.as_file().metadata()?.len() <= MAX_BYTES,
            "Kasa çok büyük"
        );
        tmp.as_file().sync_all()?;
        if new {
            tmp.persist_noclobber(path)?;
        } else {
            tmp.persist(path)?;
        }
        #[cfg(unix)]
        File::open(dir)?.sync_all()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn malformed_vault_is_rejected() {
        assert!(Vault::decode(b"TSC1").is_err());
        assert!(Vault::decode(&[0; 36]).is_err());
        let key = SecretKey::generate();
        let mut data = VERSION.to_vec();
        data.extend(key.to_bytes());
        assert_eq!(Vault::decode(&data).unwrap().key.public(), key.public());
        data.extend(key.public().as_bytes());
        assert!(Vault::decode(&data).is_err());
    }
}
