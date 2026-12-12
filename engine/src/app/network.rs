use super::*;
use iroh::{RelayMode, RelayUrl};
use std::net::Ipv4Addr;

pub(super) fn relay(input: &str) -> Result<Option<RelayUrl>> {
    if input.is_empty() {
        return Ok(None);
    }
    let url: RelayUrl = input.parse()?;
    ensure!(
        url.scheme() == "https"
            && url.host_str().is_some()
            && url.username().is_empty()
            && url.password().is_none()
            && url.query().is_none()
            && url.fragment().is_none()
            && url.path() == "/",
        "Kimlik bilgisi içermeyen HTTPS relay adresi gerekli"
    );
    Ok(Some(url))
}
pub(super) struct Link {
    pub endpoint: Endpoint,
    pub addr: SocketAddrV4,
}
impl Link {
    pub async fn open(key: iroh::SecretKey, ip: Ipv4Addr, relay: Option<RelayUrl>) -> Result<Self> {
        let mut builder = Endpoint::builder(presets::Minimal)
            .clear_ip_transports()
            .clear_relay_transports()
            .clear_address_lookup()
            .secret_key(key)
            .alpns(vec![ALPN.to_vec()]);
        let bind = if let Some(url) = relay {
            builder = builder.relay_mode(RelayMode::custom([url]));
            Ipv4Addr::UNSPECIFIED
        } else {
            ip
        };
        let endpoint = builder
            .bind_addr(SocketAddrV4::new(bind, 0))?
            .bind()
            .await?;
        let port = endpoint
            .bound_sockets()
            .into_iter()
            .find(SocketAddr::is_ipv4)
            .context("UDP adresi yok")?
            .port();
        Ok(Self {
            endpoint,
            addr: SocketAddrV4::new(ip, port),
        })
    }
}
impl Node {
    pub(crate) fn address(&self) -> SocketAddrV4 {
        self.link.read().unwrap().addr
    }
    pub(super) fn endpoint(&self) -> Endpoint {
        self.link.read().unwrap().endpoint.clone()
    }
    pub(crate) fn announcing(&self) -> bool {
        let s = self.state.lock().unwrap();
        s.visible && !s.offline
    }
    pub(super) async fn monitor(self: Arc<Self>) {
        let mut listener: Option<tokio::task::JoinHandle<()>> = None;
        loop {
            let slot = self.rebind.lock().await;
            if self.state.lock().unwrap().offline {
                if let Some(task) = listener.take() {
                    task.abort();
                }
                drop(slot);
                self.network_changed.notified().await;
                continue;
            }
            let ip = discovery::address().unwrap_or(Ipv4Addr::LOCALHOST);
            if ip != *self.address().ip() && self.relay.is_some() && !self.endpoint().is_closed() {
                // Custom relay mode binds IPv4 wildcard. Keep the live QUIC
                // endpoint and let Iroh migrate paths without dropping transfers.
                if let Some(task) = listener.take() {
                    task.abort();
                }
                self.link.write().unwrap().addr.set_ip(ip);
                {
                    let mut s = self.state.lock().unwrap();
                    s.gate = Gate::default();
                    s.pending = None;
                    s.hints.clear();
                }
                self.endpoint().network_change().await;
                self.probe.notify_one();
            } else if ip != *self.address().ip() || self.endpoint().is_closed() {
                let key = self.state.lock().unwrap().session.key().clone();
                if let Ok(link) = Link::open(key, ip, self.relay.clone()).await {
                    let old = std::mem::replace(&mut *self.link.write().unwrap(), link);
                    if let Some(handle) = listener.take() {
                        let handle: tokio::task::JoinHandle<()> = handle;
                        handle.abort();
                    }
                    {
                        let mut s = self.state.lock().unwrap();
                        s.gate = Gate::default();
                        s.pending = None;
                        s.hints.clear();
                        for a in s.access.values_mut() {
                            a.last_seen = None;
                        }
                    }
                    tokio::spawn(self.clone().accept(self.endpoint()));
                    self.probe.notify_one();
                    old.endpoint.close().await;
                }
            }
            let visible = self.announcing() && ip.is_private() && !self.endpoint().is_closed();
            if !visible {
                if let Some(handle) = listener.take() {
                    handle.abort();
                }
                self.state.lock().unwrap().discovering = false;
            } else if listener.as_ref().is_none_or(|h| h.is_finished()) {
                let node = self.clone();
                self.state.lock().unwrap().discovering = true;
                listener = Some(tokio::spawn(async move {
                    let _ = discovery::run(node.clone()).await;
                    node.state.lock().unwrap().discovering = false;
                }));
            }
            drop(slot);
            tokio::select! {_=sleep(Duration::from_secs(5))=>{},_=self.network_changed.notified()=>{}}
        }
    }

    pub(super) async fn dial(
        &self,
        id: EndpointId,
        addr: Option<SocketAddrV4>,
        internet: bool,
    ) -> Result<Connection> {
        ensure!(id != self.id, "Kendi kimliğiniz");
        let endpoint = self.endpoint();
        if let Some(addr) = addr {
            ensure!(
                crate::local(*addr.ip()) && addr.port() != 0,
                "Adres geçersiz"
            );
            let remote = EndpointAddr::new(id).with_ip_addr(addr.into());
            let wait = if internet && self.relay.is_some() {
                Duration::from_secs(2)
            } else {
                WAIT
            };
            if let Ok(Ok(conn)) = timeout(wait, endpoint.connect(remote, ALPN)).await {
                ensure!(conn.remote_id() == id, "Kimlik uyuşmuyor");
                return Ok(conn);
            }
        }
        ensure!(internet, "Yerel cihaz bulunamadı");
        self.lease(id)?;
        let url = self.relay.clone().context("Cihaz çevrimdışı")?;
        let conn = timeout(
            WAIT,
            endpoint.connect(EndpointAddr::new(id).with_relay_url(url), ALPN),
        )
        .await??;
        ensure!(conn.remote_id() == id, "Kimlik uyuşmuyor");
        Ok(conn)
    }
}
#[test]
fn opt_in() {
    assert!(relay("").unwrap().is_none());
    assert!(relay("https://relay.example.org").unwrap().is_some());
    for url in [
        "http://relay.example.org",
        "https://user@relay.example.org",
        "https://relay.example.org/?key=x",
    ] {
        assert!(relay(url).is_err());
    }
}
#[cfg(test)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn offline_resets_access() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let a = super::tests::device(tmp.path().join("a")).await?;
    let peer = iroh::SecretKey::generate().public();
    a.remember(peer)?;
    let token = a.lease(peer)?;
    a.command(json!({"op":"permission","peer":peer.to_string(),"kind":"info","enabled":true}))
        .await?;
    a.command(json!({"op":"network","offline":true})).await?;
    assert!(a.endpoint().is_closed() && token.is_cancelled());
    assert!(a.lease(peer).is_err());
    assert!(a.command(json!({"op":"invite"})).await.is_err());
    assert!(!a.announcing());
    a.command(json!({"op":"network","offline":false})).await?;
    assert!(a.lease(peer).is_ok());
    assert!(!a.state.lock().unwrap().access[&peer].info);
    a.store.shutdown().await?;
    Ok(())
}

#[cfg(test)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn observe_path() -> Result<()> {
    let t = tempfile::tempdir()?;
    let a = super::tests::device(t.path().join("a")).await?;
    let b = super::tests::device(t.path().join("b")).await?;
    a.remember(b.id)?;
    b.remember(a.id)?;
    a.hint(b.id, b.address());
    for _ in 0..2 {
        let (conn, _) = a.trusted(b.id, json!({"op":"ping"}), WAIT).await?;
        let status = a.command(json!({"op":"state"})).await?;
        assert_eq!(status["peers"][0]["route"], "direct");
        assert!(status["peers"][0]["latency"].is_u64());
        conn.close(0u32.into(), b"ok");
        a.command(json!({"op":"networkChange"})).await?;
    }
    for node in [a, b] {
        node.endpoint().close().await;
        node.store.shutdown().await?;
    }
    Ok(())
}

// Applies only to automatic probes. Never replay a mutating request on timeout.
#[derive(Default)]
pub(super) struct Retry {
    failures: u8,
    until: Option<Instant>,
}
impl Retry {
    pub(super) fn ready(&self, now: Instant) -> bool {
        self.until.is_none_or(|t| now >= t)
    }
    pub(super) fn failed(&mut self, now: Instant) {
        self.until = Some(now + Duration::from_secs(15 << self.failures));
        self.failures = (self.failures + 1).min(3);
    }
}

#[test]
fn bounded_backoff() {
    let mut retry = Retry::default();
    let mut now = Instant::now();
    for seconds in [15, 30, 60, 120, 120] {
        assert!(retry.ready(now));
        retry.failed(now);
        now += Duration::from_secs(seconds);
        assert!(!retry.ready(now - Duration::from_millis(1)));
    }
    assert!(retry.ready(now));
}
