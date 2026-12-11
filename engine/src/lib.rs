//! Shared TaigaLabs trust and local transport.
#[cfg(any(test, feature = "app"))]
mod invite;
pub mod session;
mod vault;
use anyhow::{Context, Result, ensure};
use iroh::{
    Endpoint, EndpointAddr, EndpointId, SecretKey,
    endpoint::{IncomingAddr, presets},
};
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};
use std::time::Duration;
use tokio::time::timeout;

#[derive(Clone, Copy)]
pub enum Purpose {
    Pair,
    Ping,
}

impl Purpose {
    fn protocol(self) -> &'static [u8] {
        match self {
            Self::Pair => b"taigalabs/pair/1",
            Self::Ping => b"taigalabs/ping/1",
        }
    }
}

fn local(ip: Ipv4Addr) -> bool {
    ip.is_private() || ip.is_loopback()
}

struct Lan {
    endpoint: Endpoint,
    purpose: Purpose,
}

impl Lan {
    pub async fn bind(
        key: SecretKey,
        address: SocketAddrV4,
        purpose: Purpose,
        listen: bool,
    ) -> Result<Self> {
        ensure!(local(*address.ip()), "Özel IPv4 adresi gerekli");
        let mut builder = Endpoint::builder(presets::Minimal)
            .clear_ip_transports()
            .clear_relay_transports()
            .clear_address_lookup()
            .bind_addr(SocketAddr::V4(address))?
            .secret_key(key);
        if listen {
            builder = builder.alpns(vec![purpose.protocol().to_vec()]);
        }
        let endpoint = builder.bind().await?;
        Ok(Self { endpoint, purpose })
    }

    pub fn address(&self) -> Result<SocketAddr> {
        self.endpoint
            .bound_sockets()
            .into_iter()
            .next()
            .context("UDP adresi yok")
    }

    pub async fn exchange(self, peer: EndpointId, target: Option<SocketAddrV4>) -> Result<()> {
        let result = timeout(Duration::from_secs(45), async {
            ensure!(peer != self.endpoint.id(), "Kendi kimliğinizle eşleşemezsiniz");
            if let Some(addr) = target {
                ensure!(local(*addr.ip()) && addr.port() != 0, "Geçersiz LAN hedefi");
                let remote = EndpointAddr::new(peer).with_ip_addr(SocketAddr::V4(addr));
                let conn = self.endpoint.connect(remote, self.purpose.protocol()).await?;
                ensure!(conn.remote_id() == peer, "Sunucu kimliği uyuşmuyor");
                let (mut tx, mut rx) = conn.open_bi().await?;
                tx.write_all(b"PING").await?;
                tx.finish()?;
                ensure!(rx.read_to_end(4).await? == b"PONG", "Yanıt geçersiz");
                conn.close(0u32.into(), b"ok");
            } else {
                let incoming = self.endpoint.accept().await.context("Dinleme durdu")?;
                ensure!(matches!(incoming.remote_addr(), IncomingAddr::Ip(SocketAddr::V4(addr)) if local(*addr.ip())), "LAN dışı kaynak");
                let conn = incoming.await?;
                // Only the full locally confirmed identity may open an application stream.
                ensure!(conn.remote_id() == peer, "Beklenmeyen cihaz kimliği");
                let (mut tx, mut rx) = conn.accept_bi().await?;
                ensure!(rx.read_to_end(4).await? == b"PING", "İstek geçersiz");
                tx.write_all(b"PONG").await?;
                tx.finish()?;
                ensure!(tx.stopped().await?.is_none(), "Yanıt teslim edilmedi");
            }
            Ok(())
        }).await;
        self.endpoint.close().await;
        result.context("Oturum zaman aşımı")?
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn private_addresses_only() {
        for ip in [
            "0.0.0.0",
            "8.8.8.8",
            "224.0.0.1",
            "100.64.0.1",
            "255.255.255.255",
        ] {
            assert!(!local(ip.parse().unwrap()));
        }
        assert!(local(Ipv4Addr::LOCALHOST));
        assert!(local(Ipv4Addr::new(192, 168, 1, 1)));
    }
    #[test]
    fn pairing_is_separate_from_ping() {
        assert_ne!(Purpose::Pair.protocol(), Purpose::Ping.protocol());
    }
}

#[cfg(feature = "app")]
mod app;
#[cfg(feature = "app")]
mod bridge;
#[cfg(feature = "app")]
mod discovery;
#[cfg(feature = "app")]
mod files;
