//! Single owner of the identity, durable allow-list and process lock.
use crate::{Lan, Purpose, vault::Vault};
use anyhow::{Context, Result, ensure};
use iroh::EndpointId;
use std::{
    fs::{File, OpenOptions},
    net::SocketAddrV4,
    path::PathBuf,
};
use zeroize::Zeroizing;

pub struct Session {
    vault: Vault,
    path: PathBuf,
    password: Zeroizing<String>,
    _lock: File,
}
impl Session {
    pub fn open(path: PathBuf, password: Zeroizing<String>, create: bool) -> Result<Self> {
        ensure!(
            path.is_absolute() && path.extension().is_some_and(|s| s == "tsc"),
            "Mutlak .tsc yolu gerekli"
        );
        ensure!(password.trim().chars().count() >= 16, "Parola çok kısa");
        let lock = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(path.with_extension("tsc.lock"))?;
        lock.try_lock().context("Kasa kullanımda")?;
        let vault = if create {
            ensure!(!path.try_exists()?, "Mevcut kasa değiştirilemez");
            let identity = Vault::create();
            identity.save(&path, &password, true)?;
            identity
        } else {
            Vault::load(&path, &password).context("Kasa açılamadı")?
        };
        Ok(Self {
            vault,
            path,
            password,
            _lock: lock,
        })
    }

    pub fn id(&self) -> EndpointId {
        self.vault.key.public()
    }
    pub fn peers(&self) -> impl Iterator<Item = EndpointId> + '_ {
        self.vault.peers.iter().copied()
    }
    pub fn require(&self, id: EndpointId) -> Result<()> {
        ensure!(self.vault.peers.contains(&id), "Eş kayıtlı değil");
        Ok(())
    }
    pub fn revoke(&mut self, id: EndpointId) -> Result<()> {
        self.require(id)?;
        self.vault.peers.remove(&id);
        // Fail closed in memory even when disk persistence fails.
        self.vault.save(&self.path, &self.password, false)
    }
    pub(crate) fn remember(&mut self, id: EndpointId) -> Result<()> {
        ensure!(id != self.id(), "Kendi kimliğiniz");
        if self.vault.peers.insert(id)
            && let Err(e) = self.vault.save(&self.path, &self.password, false)
        {
            self.vault.peers.remove(&id);
            return Err(e);
        }
        Ok(())
    }
    #[cfg(feature = "app")]
    pub(crate) fn key(&self) -> &iroh::SecretKey {
        &self.vault.key
    }

    pub async fn manual(
        &mut self,
        peer: EndpointId,
        bind: SocketAddrV4,
        target: Option<SocketAddrV4>,
        purpose: Purpose,
        bound: impl FnOnce(std::net::SocketAddr) -> Result<()>,
    ) -> Result<()> {
        ensure!(peer != self.id(), "Kendi kimliğiniz");
        if matches!(purpose, Purpose::Ping) {
            self.require(peer)?;
        }
        let lan = Lan::bind(self.vault.key.clone(), bind, purpose, target.is_none()).await?;
        bound(lan.address()?)?;
        lan.exchange(peer, target).await?;
        if matches!(purpose, Purpose::Pair) {
            self.remember(peer)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn persistent_trust_and_lock() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("trusted.tsc");
        let pass = Zeroizing::new(iroh::SecretKey::generate().public().to_string());
        let peer = iroh::SecretKey::generate().public();
        let open = |new| Session::open(path.clone(), pass.clone(), new);
        let mut first = open(true)?;
        let id = first.id();
        assert!(open(false).is_err());
        first.remember(peer)?;
        drop(first);
        let mut next = open(false)?;
        assert_eq!(id, next.id());
        next.require(peer)?;
        next.revoke(peer)?;
        drop(next);
        assert!(open(false)?.require(peer).is_err());
        Ok(())
    }
}
