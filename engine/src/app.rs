mod cache;
mod catalog;
mod clipboard;
mod cloud;
mod dashboard;
mod deck;
mod devices;
mod health;
mod jobs;
mod library;
mod media;
mod migration;
mod network;
mod otp;
mod personal;
mod phone;
mod places;
#[cfg(any(test, windows, target_os = "android"))]
mod playback;
mod ratelimit;
mod recovery;
mod screen;
#[cfg(any(windows, test))]
pub(crate) mod sound_mix;
mod sync;
mod update;
mod video;
mod web;
use crate::{
    discovery, files,
    invite::{Gate, Invite},
    session::Session,
};
use anyhow::{Context, Result, bail, ensure};
use cap_std::fs::Dir;
use iroh::{
    Endpoint, EndpointAddr, EndpointId,
    endpoint::{Connection, IncomingAddr, presets},
};
use iroh_blobs::{Hash, store::fs::FsStore};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    net::{SocketAddr, SocketAddrV4},
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tokio::{
    sync::{Semaphore, oneshot},
    time::{sleep, timeout},
};
use tokio_util::sync::CancellationToken;
const ALPN: &[u8] = b"taigalabs/session/3";
const WAIT: Duration = Duration::from_secs(10);
const MAX_REPLY: usize = 1024 * 1024;

struct Pending {
    peer: EndpointId,
    deadline: Instant,
    answer: oneshot::Sender<bool>,
}
struct Access {
    limiter: ratelimit::RateLimiter,
    lease: CancellationToken,
    root: Option<Arc<files::Share>>,
    share_epoch: String,
    edit: bool,
    retry: network::Retry,
    last_seen: Option<Instant>,
    last_time: Option<u64>,
    latency: Option<u64>,
    route: Option<&'static str>,
    info: bool,
    web: bool,
    clip: Option<(Instant, zeroize::Zeroizing<String>)>,
    catalog: Option<(Instant, Value)>,
    media: bool,
    notes: bool,
    ring: bool,
    can_ring: bool,
    phone: bool,
    can_phone: bool,
    alerts: bool,
    mirror: bool,
    cloud: bool,
    delegate: bool,
}
impl Default for Access {
    fn default() -> Self {
        Self {
            limiter: Default::default(),
            lease: CancellationToken::new(),
            root: None,
            share_epoch: String::new(),
            edit: false,
            retry: Default::default(),
            last_seen: None,
            last_time: None,
            latency: None,
            route: None,
            info: false,
            web: false,
            clip: None,
            catalog: None,
            media: false,
            notes: false,
            ring: false,
            can_ring: false,
            phone: false,
            can_phone: false,
            alerts: false,
            mirror: false,
            cloud: false,
            delegate: false,
        }
    }
}
struct State {
    session: Session,
    access: BTreeMap<EndpointId, Access>,
    hints: BTreeMap<EndpointId, (SocketAddrV4, Instant)>,
    gate: Gate,
    pending: Option<Pending>,
    transfer: Value,
    discovering: bool,
    standby: bool,
    visible: bool,
    offline: bool,
    media_pending: Option<deck::Request>,
    draft: Option<phone::Draft>,
    #[cfg(any(test, windows))]
    reviewed: Option<(String, Instant)>,
    notifications: Vec<Value>,
    ringing: Option<devices::Ring>,
    last_wake: Option<Instant>,
    last_ring: Option<Instant>,
}
impl State {
    // Only this device assigns event kinds. Peer text never becomes a system event.
    fn notice(&mut self, id: EndpointId, kind: &str, text: &str) {
        if self.notifications.len() >= 50 {
            self.notifications.remove(0);
        }
        self.notifications.push(
            json!({"id":id.to_string(),"at":jobs::now(),"kind":kind,"text":text,"read":false}),
        );
    }
}
pub struct Node {
    pub id: EndpointId,
    link: std::sync::RwLock<network::Link>,
    rebind: tokio::sync::Mutex<()>,
    probe: tokio::sync::Notify,
    network_changed: tokio::sync::Notify,
    schedule_changed: tokio::sync::Notify,
    restic_present: bool,
    relay: Option<iroh::RelayUrl>,
    state: Mutex<State>,
    home: PathBuf,
    store: FsStore,
    downloads: Semaphore,
    edits: Mutex<()>,
    history_lock: Mutex<()>,
    places_lock: Mutex<()>,
    backups: Semaphore,
    #[cfg(any(test, target_os = "android"))]
    export: Mutex<Option<personal::Export>>,
    incoming: Arc<Semaphore>,
    web: Mutex<web::Intake>,
    web_slot: Semaphore,
    uploads: Semaphore,
    cloud_write: Semaphore,
    replication: Semaphore,
    queue: Arc<jobs::Queue>,
    automation: sync::Automation,
    screen: screen::Screen,
}
fn field<'a>(v: &'a Value, k: &str) -> Result<&'a str> {
    v[k].as_str().context("Eksik alan")
}
fn elapsed(t: Instant) -> bool {
    t.elapsed() < Duration::from_secs(35)
}
fn was_seen(a: &Access) -> bool {
    a.last_seen.is_some_and(elapsed)
}

impl Node {
    pub async fn start(session: Session, home: PathBuf, url: &str) -> Result<Arc<Self>> {
        let node = Self::build(
            session,
            home,
            discovery::address().unwrap_or(std::net::Ipv4Addr::LOCALHOST),
            network::relay(url)?,
        )
        .await?;
        tokio::spawn(node.clone().monitor());
        tokio::spawn(node.clone().automate());

        Ok(node)
    }
    #[cfg(test)]
    async fn on_address(
        session: Session,
        home: PathBuf,
        ip: std::net::Ipv4Addr,
    ) -> Result<Arc<Self>> {
        Self::build(session, home, ip, None).await
    }
    async fn build(
        session: Session,
        home: PathBuf,
        ip: std::net::Ipv4Addr,
        relay: Option<iroh::RelayUrl>,
    ) -> Result<Arc<Self>> {
        let link = network::Link::open(session.key().clone(), ip, relay.clone()).await?;
        let home = home.canonicalize()?;
        let access = session.peers().map(|id| (id, Access::default())).collect();
        let queue = Arc::new(jobs::Queue::open(&home)?);
        let store = cache::open(
            home.join("cache"),
            queue.clone(),
            Duration::from_secs(12 * 3600),
        )
        .await?;
        let node = Arc::new(Self {
            id: session.id(),
            link: std::sync::RwLock::new(link),
            rebind: Default::default(),
            probe: Default::default(),
            network_changed: Default::default(),
            schedule_changed: Default::default(),
            restic_present: recovery::available(),
            relay,
            home: home.clone(),
            store,
            downloads: Semaphore::new(1),
            edits: Mutex::new(()),
            history_lock: Mutex::default(),
            places_lock: Mutex::default(),
            backups: Semaphore::new(1),
            #[cfg(any(test, target_os = "android"))]
            export: Mutex::new(None),
            incoming: Arc::new(Semaphore::new(8)),
            web: Default::default(),
            web_slot: Semaphore::new(1),
            uploads: Semaphore::new(1),
            cloud_write: Semaphore::new(1),
            replication: Semaphore::new(1),
            queue,
            automation: sync::Automation::open(&home)?,
            screen: Default::default(),
            state: Mutex::new(State {
                session,
                access,
                hints: BTreeMap::new(),
                gate: Gate::default(),
                pending: None,
                transfer: Value::Null,
                discovering: false,
                standby: false,
                visible: true,
                offline: false,
                media_pending: None,
                draft: None,
                #[cfg(any(test, windows))]
                reviewed: None,
                notifications: vec![],
                ringing: None,
                last_wake: None,
                last_ring: None,
            }),
        });
        tokio::spawn(node.clone().accept(node.endpoint()));
        tokio::spawn(node.clone().reconnect());
        tokio::spawn(node.clone().worker());
        Ok(node)
    }
    pub fn beacon(&self) -> String {
        crate::discovery::sign(self.state.lock().unwrap().session.key(), self.address())
    }
    pub fn hint(&self, id: EndpointId, addr: SocketAddrV4) {
        let mut s = self.state.lock().unwrap();
        s.hints.retain(|_, (_, t)| elapsed(*t));
        if s.hints.len() < 128 || s.access.contains_key(&id) {
            s.hints.insert(id, (addr, Instant::now()));
        }
    }
    fn lease(&self, id: EndpointId) -> Result<CancellationToken> {
        let s = self.state.lock().unwrap();
        ensure!(!s.offline, "Ağ durduruldu");
        s.session.require(id)?;
        Ok(s.access.get(&id).context("Yetki yok")?.lease.clone())
    }
    fn seen(&self, id: EndpointId, conn: &Connection) {
        let sample = conn.paths().iter().find(|p| p.is_selected()).map(|p| {
            (
                if p.is_relay() {
                    "relay"
                } else if p.is_ip() {
                    "direct"
                } else {
                    "unknown"
                },
                p.rtt().as_micros().div_ceil(1000) as u64,
            )
        });
        let mut state = self.state.lock().unwrap();
        if !state.offline
            && let Some(a) = state.access.get_mut(&id)
        {
            a.retry = Default::default();
            a.last_seen = Some(Instant::now());
            a.last_time = Some(jobs::now());
            a.route = sample.map(|v| v.0);
            a.latency = sample.map(|v| v.1);
        }
    }
    fn remember(&self, id: EndpointId) -> Result<()> {
        let mut s = self.state.lock().unwrap();
        ensure!(!s.offline, "Ağ durduruldu");
        s.session.remember(id)?;
        s.access.entry(id).or_default().last_seen = Some(Instant::now());
        Ok(())
    }
    async fn accept(self: Arc<Self>, endpoint: Endpoint) {
        let slots = self.incoming.clone();
        while let Some(incoming) = endpoint.accept().await {
            let source = match incoming.remote_addr() {
                IncomingAddr::Ip(SocketAddr::V4(addr)) if crate::local(*addr.ip()) => Some(addr),
                IncomingAddr::Ip(_) if self.relay.is_some() => None,
                IncomingAddr::Relay { url, .. } if self.relay.as_ref() == Some(&url) => None,
                _ => continue,
            };
            let Ok(slot) = slots.clone().try_acquire_owned() else {
                continue;
            };
            let node = self.clone();
            tokio::spawn(async move {
                let _slot = slot;
                if let Ok(Ok(conn)) = timeout(WAIT, incoming).await {
                    let _ = node.serve(conn, source).await;
                }
            });
        }
    }
    fn inbound_lease(&self, id: EndpointId, op: &str) -> Result<CancellationToken> {
        use ratelimit::RateClass::*;
        let mut s = self.state.lock().unwrap();
        ensure!(!s.offline, "Ağ durduruldu");
        s.session.require(id)?;
        ensure!(
            op == "ping" || !s.session.support(id),
            "Destek cihazı izole"
        );
        let a = s.access.get_mut(&id).context("Eş yok")?;
        // Never count interactive media, input or per-file chunks as admin calls.
        let class = match op {
            "ping" | "info" => Some(Read),
            "note" => Some(Write),
            "phoneDraft" | "alertCounts" | "mediaRequest" | "clip" | "apps" | "webOffer"
            | "ring" => Some(Sensitive),
            _ => None,
        };
        if let Some(bucket) = class {
            a.limiter
                .check("peer", bucket, Instant::now())
                .map_err(|_| anyhow::anyhow!("İstek sınırı aşıldı"))?;
        }
        Ok(a.lease.clone())
    }
    async fn serve(&self, conn: Connection, source: Option<SocketAddrV4>) -> Result<()> {
        let id = conn.remote_id();
        let (mut tx, mut rx) = timeout(WAIT, conn.accept_bi()).await??;
        let req: Value = serde_json::from_slice(&timeout(WAIT, rx.read_to_end(8192)).await??)?;
        let op = field(&req, "op")?;
        if op == "pair" {
            let source = source.context("İlk eşleşme yerel ağda yapılmalı")?;
            let (send, recv) = oneshot::channel();
            let deadline = {
                let mut s = self.state.lock().unwrap();
                ensure!(s.visible && !s.offline, "Eşleştirme ekranı kapalı");
                let deadline = s.gate.claim(field(&req, "invite")?, id)?;
                s.pending = Some(Pending {
                    peer: id,
                    deadline,
                    answer: send,
                });
                deadline
            };
            ensure!(
                timeout(deadline.saturating_duration_since(Instant::now()), recv).await??
                    && deadline > Instant::now(),
                "Onay alınmadı"
            );
            self.remember(id)?;
            self.hint(id, source);
            tx.write_all(b"true").await?;
            tx.finish()?;
            timeout(WAIT, tx.stopped()).await??;
            return Ok(());
        }
        let token = self.inbound_lease(id, op)?;
        self.seen(id, &conn);
        let work = async {
            if op == "video1" {
                return self
                    .send_video(
                        id,
                        tx,
                        req["tickets"] == true,
                        (req["audio"] == "pcm48-v1").then_some(&conn),
                    )
                    .await;
            }
            let value = if matches!(op, "cloudCopy" | "cloudList" | "cloudGet" | "cloudPut") {
                self.can_store(id)?;
                match op {
                    "cloudCopy" => self.replicate(id, &req).await?,
                    "cloudList" => self.cloud_list(&req)?,
                    "cloudPut" => self.cloud_receive(id, conn.clone(), &req).await?,
                    _ => return self.cloud_serve(conn.clone(), &req, tx).await,
                }
            } else if matches!(op, "mirrorGet" | "mirrorList") {
                ensure!(
                    self.state
                        .lock()
                        .unwrap()
                        .access
                        .get(&id)
                        .is_some_and(|a| a.mirror),
                    "Eşitleme izni yok"
                );
                let root = self.area("workspace")?;
                let path = field(&req, "path")?;
                if op == "mirrorGet" {
                    return files::provide(&root, path, &self.home, conn.clone(), tx).await;
                }
                files::list(&root, path)?
            } else if op == "view" {
                self.view(id)?
            } else if op == "input" {
                self.input(id, &req)?
            } else if op == "frame" {
                self.frame(id)?
            } else if op == "info" {
                ensure!(
                    self.state
                        .lock()
                        .unwrap()
                        .access
                        .get(&id)
                        .is_some_and(|a| a.info),
                    "Bilgi izni yok"
                );
                self.metrics()
            } else if op == "ring" {
                self.ring(id).await?
            } else if op == "phoneDraft" {
                self.propose_phone(id, &req)?
            } else if op == "alertCounts" {
                self.incoming_counts(id, &req)?
            } else if op == "mediaRequest" {
                self.request_media(id, &req)?
            } else if op == "clip" {
                self.take_clip(id)?
            } else if op == "apps" {
                self.consume_catalog(id)?
            } else if op == "webOffer" {
                self.propose(id, &req)?
            } else if op == "note" {
                let text = field(&req, "text")?;
                ensure!(!text.is_empty() && text.len() <= 2048, "İleti boyutu");
                let mut s = self.state.lock().unwrap();
                ensure!(s.access.get(&id).is_some_and(|a| a.notes), "Mesaj izni yok");
                ensure!(!token.is_cancelled(), "İzin kaldırıldı");
                s.notice(id, "İleti", text);
                json!(true)
            } else if op == "ping" {
                let state = self.state.lock().unwrap();
                json!({"version":concat!(env!("CARGO_PKG_VERSION"),"-dev"),"phone":cfg!(target_os="android")&&state.visible&&state.access.get(&id).is_some_and(|a|a.phone),"ring":cfg!(target_os="android")&&state.visible&&state.access.get(&id).is_some_and(|a|a.ring)})
            } else {
                let (root, epoch) = self
                    .state
                    .lock()
                    .unwrap()
                    .access
                    .get(&id)
                    .and_then(|a| a.root.clone().map(|r| (r, a.share_epoch.clone())))
                    .context("Paylaşım izni yok")?;
                let path = field(&req, "path")?;
                if !req["epoch"].is_null() && op != "getBound" {
                    ensure!(req["epoch"] == epoch, "Paylaşım değişti, listeyi yenileyin");
                }
                match op {
                    "list" => root.list(path)?,
                    "epoch" => json!(epoch),
                    "getBound" if req["epoch"] != epoch => json!({"changed":true}),
                    "browse" => {
                        let can_edit = self
                            .state
                            .lock()
                            .unwrap()
                            .access
                            .get(&id)
                            .is_some_and(|a| a.edit);
                        json!({"rows":root.list(path)?,"editable":can_edit,"epoch":epoch})
                    }
                    "edit" => self.remote_edit(id, &req)?,
                    "range" => {
                        root.check(path)?;
                        media::range(&root.dir, path, &req, &epoch)?
                    }
                    "preview" => {
                        root.check(path)?;
                        library::preview(&root.dir, path)?
                    }
                    "get" | "getBound" => {
                        root.check(path)?;
                        return files::provide(&root.dir, path, &self.home, conn.clone(), tx).await;
                    }
                    _ => bail!("İşlem desteklenmiyor"),
                }
            };
            let payload = serde_json::to_vec(&value)?;
            ensure!(payload.len() <= MAX_REPLY, "Liste büyük");
            tx.write_all(&payload).await?;
            tx.finish()?;
            timeout(WAIT, tx.stopped()).await??;
            Ok(())
        };
        tokio::select! {biased;
            _=token.cancelled()=>{conn.close(1u32.into(),b"revoked");bail!("İzin iptal edildi")},
            result=work=>result
        }
    }

    async fn request(
        &self,
        id: EndpointId,
        addr: Option<SocketAddrV4>,
        msg: Value,
        wait: Duration,
    ) -> Result<(Connection, Value)> {
        let conn = self.dial(id, addr, msg["op"] != "pair").await?;
        let (mut tx, mut rx) = timeout(WAIT, conn.open_bi()).await??;
        timeout(WAIT, tx.write_all(&serde_json::to_vec(&msg)?)).await??;
        tx.finish()?;
        let response = timeout(wait, rx.read_to_end(MAX_REPLY)).await??;
        Ok((conn, serde_json::from_slice(&response)?))
    }

    async fn trusted(
        &self,
        id: EndpointId,
        request: Value,
        wait: Duration,
    ) -> Result<(Connection, Value)> {
        let token = self.lease(id)?;
        ensure!(
            matches!(
                request["op"].as_str(),
                Some("view" | "frame" | "input" | "ping")
            ) || !self.state.lock().unwrap().session.support(id),
            "Destek cihazına yalnız oturum bağlantısı"
        );
        let addr = self.state.lock().unwrap().hints.get(&id).map(|v| v.0);
        tokio::select! {biased;
            _=token.cancelled()=>bail!("İzin iptal edildi"),
            response=self.request(id,addr,request,wait)=>{let pair=response?;self.seen(id,&pair.0);Ok(pair)}
        }
    }

    fn wake_schedulers(&self) {
        self.network_changed.notify_one();
        self.schedule_changed.notify_one();
        self.queue.changed.notify_one();
        self.queue.wake.notify_one();
    }
    async fn reconnect(self: Arc<Self>) {
        loop {
            let waiting = self.queue.waiting();
            if waiting.is_empty() || !self.announcing() {
                self.queue.changed.notified().await;
                continue;
            }
            let ids: Vec<_> = {
                let s = self.state.lock().unwrap();
                s.access
                    .keys()
                    .filter(|id| {
                        !s.offline
                            && s.visible
                            && waiting.contains(*id)
                            && !was_seen(&s.access[*id])
                            && s.access[*id].retry.ready(Instant::now())
                            && (self.relay.is_some() || s.hints.contains_key(*id))
                    })
                    .copied()
                    .collect()
            };
            use futures_util::StreamExt;
            futures_util::stream::iter(ids)
                .for_each_concurrent(4, |id| {
                    let node = self.clone();
                    async move {
                        let start = Instant::now();
                        if let Ok((conn, caps)) = node.trusted(id, json!({"op":"ping"}), WAIT).await
                        {
                            if let Some(a) = node.state.lock().unwrap().access.get_mut(&id) {
                                a.can_phone = caps["phone"] == true;
                                a.can_ring = caps["ring"] == true;
                            }
                            node.queue.wake.notify_one();
                            conn.close(0u32.into(), b"ok");
                        } else {
                            let mut s = node.state.lock().unwrap();
                            if !s.offline
                                && let Some(a) = s.access.get_mut(&id)
                                && a.last_seen.is_none_or(|t| t < start)
                            {
                                a.retry.failed(Instant::now());
                            }
                        }
                    }
                })
                .await;
            tokio::select! {
                _=sleep(Duration::from_secs(15))=>{},
                _=self.queue.changed.notified()=>{},
                _=self.probe.notified()=> {
                    for a in self.state.lock().unwrap().access.values_mut() {
                        a.retry = Default::default();
                    }
                }
            }
        }
    }

    async fn share_id(&self, id: EndpointId, req: &Value) -> Result<String> {
        let value = if let Some(epoch) = req["epoch"].as_str() {
            epoch.to_owned()
        } else {
            let (_, result) = self
                .trusted(id, json!({"op":"epoch","path":""}), WAIT)
                .await?;
            result
                .as_str()
                .context("Paylaşan uygulamayı güncelleyin")?
                .to_owned()
        };
        ensure!(
            value.len() == 32 && value.bytes().all(|b| b.is_ascii_hexdigit()),
            "Paylaşım kimliği geçersiz"
        );
        Ok(value)
    }
    async fn download(&self, id: EndpointId, path: &str) -> Result<Value> {
        self.fetch_job(id, path, None).await
    }
    async fn fetch_job(
        &self,
        id: EndpointId,
        path: &str,
        job: Option<&jobs::Job>,
    ) -> Result<Value> {
        let _permit = self
            .downloads
            .try_acquire()
            .context("Başka aktarım sürüyor")?;
        let token = self.lease(id)?;
        let name = path.rsplit('/').next().context("Dosya adı yok")?;
        let name = job.map_or(name, |j| j.name.as_str());
        files::filename(name)?;
        let mut inbox = if let Some(j) = job.filter(|j| j.source == "mirrorGet") {
            self.home
                .join("mirrors")
                .join(id.to_string())
                .join(j.id.to_string())
        } else {
            self.home.join("inbox").join(id.to_string())
        };
        if job.is_some_and(|j| j.tree) {
            let mut dir = self.area("inbox")?;
            inbox = self.home.join("inbox");
            for part in std::iter::once(id.to_string())
                .chain(job.and_then(|j| j.batch).map(|n| format!("Aktarim-{n}")))
                .chain(
                    path.rsplit_once('/')
                        .into_iter()
                        .flat_map(|(p, _)| p.split('/'))
                        .map(str::to_owned),
                )
            {
                files::filename(&part)?;
                if let Err(e) = dir.create_dir(&part)
                    && e.kind() != std::io::ErrorKind::AlreadyExists
                {
                    return Err(e.into());
                }
                dir = dir.open_dir(files::relative(&dir, &part)?)?;
                inbox.push(part);
            }
        } else {
            std::fs::create_dir_all(&inbox)?;
        }
        ensure!(
            inbox.canonicalize()? == inbox,
            "Hedef bağlantısı reddedildi"
        );
        let dest = inbox.join(name);
        if dest.try_exists()? {
            if let Some(job) = job
                && let Some(hash) = &job.hash
                && std::fs::symlink_metadata(&dest)?.is_file()
            {
                let mut h = blake3::Hasher::new();
                let file = dest.clone();
                let actual = tokio::task::spawn_blocking(move || -> Result<String> {
                    h.update_reader(std::fs::File::open(file)?)?;
                    Ok(h.finalize().to_hex().to_string())
                })
                .await??;
                if &actual == hash {
                    return Ok(json!({"hash":hash,"destination":dest}));
                }
            }
            bail!("Hedef dosya zaten var")
        }
        self.state.lock().unwrap().transfer = json!({"name":name,"done":0});
        let task = async {
            let mut initial = None;
            for attempt in 0..4 {
                if attempt > 0 {
                    sleep(Duration::from_secs(1 << attempt)).await;
                }
                let response = self
                    .trusted(
                        id,
                        match job {
                            Some(j) if j.source == "get" && j.stamp.is_some() => {
                                json!({"op":"getBound","path":path,"epoch":j.stamp})
                            }
                            _ => json!({"op":job.map_or("get",|j|j.source.as_str()),"path":path}),
                        },
                        Duration::from_secs(600),
                    )
                    .await;
                let Ok((conn, meta)) = response else { continue };
                ensure!(
                    meta["changed"] != true,
                    "Paylaşım değişti. İşi iptal edip dosyayı yeniden seçin."
                );
                let hash: Hash = field(&meta, "hash")?.parse()?;
                let bytes = meta["bytes"].as_u64().context("Boyut yok")?;
                ensure!(
                    *initial.get_or_insert((hash, bytes)) == (hash, bytes),
                    "Kaynak değişti"
                );
                if let Some(job) = job {
                    ensure!(
                        job.source != "cloudGet" || hash.to_hex() == path,
                        "Yanlış Cloud sürümü"
                    );
                    ensure!(
                        job.modified
                            .as_ref()
                            .is_none_or(|stamp| meta["modified"] == stamp.as_str()),
                        "Kaynak dosya incelemeden sonra değişti"
                    );
                    self.queue.pin(job.id, hash, bytes)?;
                }
                let _protect = self.store.tags().temp_tag(hash).await?;
                let start = Instant::now();
                let base = self.store.remote().local(hash).await?.local_bytes();
                let result = files::receive(&self.store, conn.clone(), hash, bytes, |done| {
                    self.state.lock().unwrap().transfer =
                        {
                      let speed=(done.saturating_sub(base) as f64/start.elapsed().as_secs_f64().max(0.05)) as u64;
                      json!({"name":name,"done":done,"bytes":bytes,"speed":speed,"eta":bytes.saturating_sub(done).checked_div(speed)})
                    };
                })
                .await;
                conn.close(0u32.into(), b"done");
                if result.is_err() {
                    continue;
                }
                files::publish(&self.store, hash, bytes, &dest).await?;
                return Ok(json!({"hash":hash.to_hex(),"destination":dest}));
            }
            bail!("Aktarım kesildi, doğrulanan parçalar korundu")
        };
        let result = tokio::select! {biased;
            _=token.cancelled()=>Err(anyhow::anyhow!("İzin iptal edildi")),
            result=task=>result
        };
        self.state.lock().unwrap().transfer = Value::Null;
        result
    }

    pub(crate) fn reauthenticate(&self, password: &str) -> Result<()> {
        self.state
            .lock()
            .unwrap()
            .session
            .authenticate("login", password, "")?;
        Ok(())
    }
    pub async fn command(&self, msg: Value) -> Result<Value> {
        let op = field(&msg, "op")?;
        let peer = || -> Result<EndpointId> { Ok(field(&msg, "peer")?.parse()?) };
        match op {
            "network" => {
                let _slot = self.rebind.lock().await;
                let offline = msg["offline"].as_bool().context("Ağ seçimi gerekli")?;
                {
                    let mut s = self.state.lock().unwrap();
                    s.offline = offline;
                    if offline {
                        for a in s.access.values_mut() {
                            a.lease.cancel();
                            *a = Access {
                                last_time: a.last_time,
                                ..Default::default()
                            };
                        }
                        s.gate = Gate::default();
                        s.pending = None;
                        s.hints.clear();
                        s.standby = false;
                        s.discovering = false;
                    }
                }
                if offline {
                    self.web.lock().unwrap().stop_all();
                    self.stop_screen();
                    self.endpoint().close().await;
                }
                self.wake_schedulers();
                Ok(Value::Null)
            }
            #[cfg(windows)]
            "localPackage" => self.local_package(msg).await,
            #[cfg(windows)]
            "localUpdates" => {
                ensure!(
                    msg["confirm"] == true
                        && msg["peer"].is_null()
                        && self.state.lock().unwrap().visible,
                    "Yerel onay gerekli"
                );
                let _slot = self.backups.try_acquire().context("Yerel motor meşgul")?;
                let result = tokio::task::spawn_blocking(catalog::check_apps).await?;
                self.state.lock().unwrap().notice(
                    self.id,
                    "Taiga Apps",
                    if result.is_ok() {
                        "WinGet listesi alındı"
                    } else {
                        "WinGet kontrolü başarısız"
                    },
                );
                Ok(json!(result?))
            }
            #[cfg(windows)]
            "localApps" => {
                let _slot = self.backups.try_acquire().context("Yerel motor meşgul")?;
                Ok(json!(
                    tokio::task::spawn_blocking(recovery::programs).await??
                ))
            }
            "profiles" => self.profiles(&msg),
            "phoneDraft" | "alertCounts" => self.send_phone_data(peer()?, &msg).await,
            "phoneDecision" => self.decide_phone(&msg),
            "decideMedia" => self.decide_media(&msg),
            "mediaRequest" => Ok(self.trusted(peer()?, msg, WAIT).await?.1),
            "offerClip" => self.offer_clip(peer()?, &msg),
            "clip" => self.request_clip(peer()?).await,
            "history" => self.history(&msg),
            "shareApps" => self.share_catalog(peer()?, &msg),
            "apps" => Ok(self.trusted(peer()?, msg, WAIT).await?.1),
            "readNotes" | "clearNotes" => {
                let mut s = self.state.lock().unwrap();
                if op == "clearNotes" {
                    s.notifications.clear()
                } else {
                    for n in &mut s.notifications {
                        n["read"] = json!(true);
                    }
                }
                Ok(Value::Null)
            }
            "peerUpdate" => self.peer_update(peer()?, &msg).await,
            "checkUpdate" => {
                let _slot = self.backups.try_acquire().context("Motor meşgul")?;
                tokio::task::spawn_blocking(move || update::check(&msg)).await?
            }
            "webOffer" if msg["peer"].is_null() => self.propose(self.id, &msg),
            "webOffer" => Ok(self.trusted(peer()?, msg, WAIT).await?.1),
            "webRun" => {
                let result = self.web_run(msg).await;
                self.state.lock().unwrap().notice(
                    self.id,
                    "İndirme",
                    if result.is_ok() {
                        "İçerik doğrulandı ve kaydedildi"
                    } else {
                        "İndirme tamamlanmadı"
                    },
                );
                result
            }
            "webPause" | "webCancel" => {
                self.web_control(msg["id"].as_u64().context("İş numarası")?, op)
            }
            "webList" => Ok(self.web.lock().unwrap().report()),
            "vault" => self.personal(msg).await,
            "wakeLan" => self.wake_lan(&msg),
            "rule" => self.rule(peer()?, &msg),
            "rules" => Ok(self.automation.report()),
            "power" => {
                self.automation.power(&msg);
                self.queue.wake.notify_one();
                Ok(Value::Null)
            }
            "scan" => self.scan(peer()?).await,
            "networkChange" => {
                self.network_changed.notify_one();
                let endpoint = self.endpoint();
                if !endpoint.is_closed() {
                    endpoint.network_change().await;
                    self.probe.notify_one();
                }
                Ok(Value::Null)
            }
            "health" => self.health_report(&msg).await,
            "diagnose" => self.diagnose(peer()?).await,
            "standby" => {
                let mut s = self.state.lock().unwrap();
                ensure!(s.visible && !s.offline, "Ön planda etkinleştirin");
                s.standby = msg["enabled"] == true && msg["confirm"] == true;
                Ok(Value::Null)
            }
            "visibility" => {
                let mut s = self.state.lock().unwrap();
                s.visible = msg["visible"] == true;
                if !s.visible {
                    #[cfg(any(test, windows))]
                    {
                        s.reviewed = None;
                    }
                    s.pending = None;
                    s.gate = Gate::default();
                    s.draft = None;
                    s.media_pending = None;
                    s.ringing = None;
                    for access in s.access.values_mut() {
                        access.catalog = None;
                        access.clip = None;
                    }
                }
                drop(s);
                self.wake_schedulers();
                Ok(Value::Null)
            }
            "role" => {
                let id = peer()?;
                ensure!(msg["confirm"] == true, "Yerel onay gerekli");
                let support = match field(&msg, "role")? {
                    "support" => true,
                    "standard" => false,
                    _ => bail!("Geçersiz rol"),
                };
                {
                    let mut s = self.state.lock().unwrap();
                    let a = s.access.get_mut(&id).context("Eş yok")?;
                    a.lease.cancel();
                    *a = Access::default();
                    s.session.set_support(id, support)?;
                    s.ringing.take_if(|r| r.id == id);
                    s.notice(
                        id,
                        "Güvenlik",
                        if support {
                            "Destek cihazı izole edildi"
                        } else {
                            "Standart rol atandı, önceki izinler kaldırıldı"
                        },
                    );
                }
                self.automation.forget(id)?;
                self.queue.revoke(id)?;
                self.forget_places(id)?;
                Ok(Value::Null)
            }
            "permission" => {
                let mut s = self.state.lock().unwrap();
                ensure!(!s.offline, "Ağ durduruldu");
                ensure!(!s.session.support(peer()?), "Destek cihazı izole");
                let id = peer()?;
                let a = s.access.get_mut(&id).context("Eş yok")?;
                let kind = field(&msg, "kind")?;
                let enabled = msg["enabled"] == true;
                match kind {
                    "info" => a.info = msg["enabled"] == true,
                    "delegate" => {
                        ensure!(a.cloud || msg["enabled"] != true, "Önce Cloud izni verin");
                        a.lease.cancel();
                        a.lease = CancellationToken::new();
                        a.delegate = msg["enabled"] == true;
                    }
                    "cloud" => {
                        a.lease.cancel();
                        a.lease = CancellationToken::new();
                        a.cloud = msg["enabled"] == true;
                        if !a.cloud {
                            a.delegate = false;
                        }
                    }
                    "mirror" => {
                        a.lease.cancel();
                        a.lease = CancellationToken::new();
                        a.mirror = msg["enabled"] == true;
                    }
                    "ring" => a.ring = msg["enabled"] == true,
                    "web" => {
                        a.web = msg["enabled"] == true;
                        if !a.web {
                            a.lease.cancel();
                            a.lease = CancellationToken::new();
                        }
                    }
                    "phone" if cfg!(any(test, target_os = "android")) => a.phone = enabled,
                    "alerts" => a.alerts = enabled,
                    "media" => a.media = enabled,
                    "notes" => a.notes = msg["enabled"] == true,
                    _ => bail!("Yetki tanımsız"),
                }
                if kind == "ring" && !enabled {
                    s.ringing.take_if(|r| r.id == id);
                }
                if kind == "phone" && !enabled {
                    s.draft.take_if(|d| d.id == id);
                }
                if kind == "media" && !enabled {
                    s.media_pending.take_if(|r| r.id == id);
                }
                let label = match kind {
                    "phone" => "Telefon taslağı",
                    "alerts" => "Bildirim özeti",
                    "media" => "Medya",
                    "cloud" => "Cloud",
                    "delegate" => "Kopya gönderme",
                    "web" => "İndirme",
                    "ring" => "Çaldırma",
                    "mirror" => "Eşitleme",
                    "notes" => "İleti",
                    _ => "Cihaz bilgisi",
                };
                let action = if enabled { "verildi" } else { "kaldırıldı" };
                s.notice(id, "Güvenlik", &format!("{label} izni {action}"));
                Ok(Value::Null)
            }
            "cloudPut" => {
                self.cloud_send(
                    if msg["peer"].is_null() {
                        self.id
                    } else {
                        peer()?
                    },
                    field(&msg, "path")?,
                )
                .await
            }
            "cloudSave" => self.cloud_save(&msg),
            "cloudCopy" if msg["peer"].is_null() => self.replicate(self.id, &msg).await,
            "cloudCopy" => Ok(self
                .trusted(peer()?, msg, Duration::from_secs(1800))
                .await?
                .1),
            "cloudList" if msg["peer"].is_null() => self.cloud_list(&msg),
            "screenStop" => {
                self.stop_screen();
                Ok(Value::Null)
            }
            "ringAck" => self.ring_ack(peer()?, msg["played"] == true),
            "ring" | "view" | "input" | "frame" | "info" | "note" | "cloudList" => {
                let (_, value) = self.trusted(peer()?, msg, WAIT).await?;
                Ok(value)
            }
            #[cfg(windows)]
            "inventory" => recovery::inventory(&self.home, &msg),
            "recovery" => {
                let kind = match msg["action"].as_str() {
                    Some("backup") => Some("Yedekleme"),
                    Some("check") => Some("Bütünlük kontrolü"),
                    Some("restore") => Some("Kurtarma"),
                    _ => None,
                };
                let result = self.recovery(msg).await;
                if let Some(kind) = kind {
                    self.state.lock().unwrap().notice(
                        self.id,
                        kind,
                        if result.is_ok() {
                            "İşlem tamamlandı"
                        } else {
                            "İşlem tamamlanamadı"
                        },
                    );
                }
                result
            }
            "suggested" => Ok(recovery::suggested()),
            "tree" => {
                let id = peer()?;
                let epoch = self.share_id(id, &msg).await?;
                let paths = self.walk(Some(id), field(&msg, "path")?, "", 4096).await?;
                ensure!(
                    paths.iter().all(|p| p["epoch"] == epoch),
                    "Paylaşım değişti"
                );
                self.lease(id)?;
                Ok(json!(self.queue.tree(id, &paths, &epoch, false)?.0))
            }
            "migration" => self.migrate(peer()?, &msg).await,
            "search" => {
                let term = field(&msg, "term")?.trim().to_lowercase();
                ensure!(!term.is_empty(), "Arama metni gerekli");
                let id = if msg["peer"].is_null() {
                    None
                } else {
                    Some(peer()?)
                };
                Ok(json!(self.walk(id, "", &term, 200).await?))
            }
            "places" => self.places(&msg),
            "local" => self.local_file(&msg),
            "range" | "browse" | "edit" | "preview" => {
                let (_, v) = self.trusted(peer()?, msg, WAIT).await?;
                Ok(v)
            }
            "saveVersion" => {
                let job_id = msg["id"].as_u64().context("Sürüm gerekli")?;
                let j = self
                    .queue
                    .snapshot()
                    .into_iter()
                    .find(|j| j.id == job_id && j.status == jobs::Status::Done)
                    .context("Tamamlanmış sürüm yok")?;
                self.apply_version(
                    &j,
                    j.hash.as_deref().context("Özet yok")?,
                    field(&msg, "dest")?,
                    None,
                )?;
                Ok(Value::Null)
            }
            "migrationStatus" => Ok(self.queue.migrations()),
            "jobs" => Ok(json!(self.queue.snapshot())),
            "enqueue" => {
                let id = peer()?;
                self.lease(id)?;
                let path = field(&msg, "path")?;
                let name = msg["name"]
                    .as_str()
                    .unwrap_or_else(|| path.rsplit('/').next().unwrap_or_default());
                let epoch = if msg["cloud"] == true {
                    None
                } else {
                    Some(self.share_id(id, &msg).await?)
                };
                Ok(json!(self.queue.add(
                    id,
                    path,
                    if msg["cloud"] == true {
                        "cloudGet"
                    } else {
                        "get"
                    },
                    name,
                    epoch.as_deref()
                )?))
            }
            "pause" | "resume" | "cancel" => {
                self.queue
                    .control(msg["id"].as_u64().context("İş kimliği")?, op)?;
                Ok(Value::Null)
            }
            "panel" => self.panel(&msg),
            "state" => {
                let need_power = self.announcing() && self.automation.needs_power();
                let mut s = self.state.lock().unwrap();
                if s.pending
                    .as_ref()
                    .is_some_and(|p| p.deadline <= Instant::now() || p.answer.is_closed())
                {
                    s.pending = None;
                }
                for a in s.access.values_mut() {
                    a.clip
                        .take_if(|(at, _)| at.elapsed() >= Duration::from_secs(60));
                    a.catalog
                        .take_if(|(at, _)| at.elapsed() >= Duration::from_secs(90));
                }
                let phone = s.phone_prompt();
                let media = s.media_prompt();
                let peers:Vec<_>=s.access.iter().map(|(id,a)|json!({"id":id.to_string(),"support":s.session.support(*id),"online":was_seen(a),"sharing":a.root.is_some(),"edit":a.edit,"latency":a.latency,"route":a.route,"last":a.last_time,"info":a.info,"mirror":a.mirror,"ring":a.ring,"canRing":a.can_ring,"canPhone":a.can_phone,"phone":a.phone,"alerts":a.alerts,"web":a.web,"media":a.media,"notes":a.notes,"delegate":a.delegate,"cloud":a.cloud})).collect();
                let nearby: Vec<_> = s
                    .hints
                    .iter()
                    .filter(|(id, (_, t))| elapsed(*t) && !s.access.contains_key(*id))
                    .map(|(id, _)| id.to_string())
                    .collect();
                Ok(
                    json!({"id":self.id.to_string(),"peers":peers,"nearby":nearby,"updateKey":update::configured(),"standby":s.standby,"version":concat!(env!("CARGO_PKG_VERSION"),"-dev"),"offline":s.offline,"viewer":self.viewer(),"needsPower":need_power,"transfer":s.transfer,
                    "pending":s.pending.as_ref().map(|p|p.peer.to_string()),"discovery":s.discovering,"ring":s.ringing.as_ref().filter(|r|s.visible&&!r.answer.is_closed()&&s.access.get(&r.id).is_some_and(|a|a.ring)).map(|r|r.id.to_string()),"restic":self.restic_present,"relay":self.relay.is_some(),"media":media,"phoneDraft":phone,"notes":s.notifications}),
                )
            }
            "invite" => {
                let mut s = self.state.lock().unwrap();
                ensure!(s.visible && !s.offline, "Eşleştirme ekranı kapalı");
                ensure!(
                    !self.address().ip().is_loopback() || cfg!(test),
                    "Yerel ağ yok"
                );
                let invite = Invite::issue(s.session.key(), self.address())?;
                let value = json!(invite.text);
                s.pending = None;
                s.gate.replace(invite);
                Ok(value)
            }
            "cancelInvite" => {
                let mut s = self.state.lock().unwrap();
                s.pending = None;
                s.gate = Gate::default();
                Ok(Value::Null)
            }
            "approve" => {
                let mut s = self.state.lock().unwrap();
                let p = s.pending.as_ref().context("İstek yok")?;
                ensure!(
                    p.peer == peer()? && p.deadline > Instant::now(),
                    "Geçersiz onay"
                );
                s.pending
                    .take()
                    .unwrap()
                    .answer
                    .send(true)
                    .map_err(|_| anyhow::anyhow!("İstek sonlandı"))?;
                Ok(Value::Null)
            }
            "pair" => {
                let invite = Invite::parse(field(&msg, "invite")?)?;
                let id = invite.host;
                let remaining = invite.deadline.saturating_duration_since(Instant::now());
                let (_, ok) = timeout(
                    remaining,
                    self.request(
                        id,
                        Some(invite.address),
                        json!({"op":"pair","invite":invite.text}),
                        remaining,
                    ),
                )
                .await??;
                ensure!(ok == true, "Eşleşme onayı yok");
                self.remember(id)?;
                self.hint(id, invite.address);
                Ok(json!(id.to_string()))
            }
            "revoke" => {
                let id = peer()?;
                let mut s = self.state.lock().unwrap();
                s.pending = None;
                s.gate = Gate::default();
                if let Some(a) = s.access.remove(&id) {
                    a.lease.cancel();
                }
                s.session.revoke(id)?;
                s.ringing.take_if(|r| r.id == id);
                s.notice(id, "Güvenlik", "Cihaz erişimi kaldırıldı");
                drop(s);
                self.automation.forget(id)?;
                self.queue.revoke(id)?;
                self.forget_places(id)?;
                Ok(Value::Null)
            }
            "share" => {
                let id = peer()?;
                let mut s = self.state.lock().unwrap();
                ensure!(!s.offline, "Ağ durduruldu");
                ensure!(!s.session.support(id), "Destek cihazı izole");
                let access = s.access.get_mut(&id).context("Eş yok")?;
                let edit = msg["workspace"] == true && msg["confirm"] == true;
                let root = if edit {
                    Some(Arc::new(files::Share {
                        dir: self.area("workspace")?,
                        only: None,
                    }))
                } else if let Some(path) = msg["path"].as_str() {
                    let path = std::fs::canonicalize(path)?;
                    ensure!(
                        !self.home.starts_with(&path) && !path.starts_with(&self.home),
                        "Uygulama dizini paylaşılamaz"
                    );
                    let (directory, only) = if msg["file"] == true {
                        ensure!(path.is_file(), "Dosya gerekli");
                        let name = path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .context("Dosya adı")?;
                        files::filename(name)?;
                        (path.parent().context("Üst dizin")?, Some(name.to_owned()))
                    } else {
                        (path.as_path(), None)
                    };
                    let dir = Dir::open_ambient_dir(directory, cap_std::ambient_authority())?;
                    Some(Arc::new(files::Share { dir, only }))
                } else {
                    None
                };
                use chacha20poly1305::aead::{OsRng, rand_core::RngCore};
                let mut nonce = [0; 16];
                OsRng
                    .try_fill_bytes(&mut nonce)
                    .map_err(|_| anyhow::anyhow!("Paylaşım kimliği üretilemedi"))?;
                access.share_epoch = data_encoding::HEXLOWER.encode(&nonce);
                access.lease.cancel();
                access.lease = CancellationToken::new();
                access.root = root;
                access.edit = edit;
                Ok(Value::Null)
            }
            "list" => {
                let (_, list) = self
                    .trusted(
                        peer()?,
                        json!({"op":"list","path":field(&msg,"path")?}),
                        WAIT,
                    )
                    .await?;
                Ok(list)
            }
            "get" => self.download(peer()?, field(&msg, "path")?).await,
            _ => bail!("Bilinmeyen işlem"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, net::Ipv4Addr};
    use zeroize::Zeroizing;
    pub(super) async fn device(home: PathBuf) -> Result<Arc<Node>> {
        fs::create_dir_all(&home)?;
        let pass = Zeroizing::new(iroh::SecretKey::generate().public().to_string());
        let s = Session::open(home.join("device.tsc"), pass, true)?;
        Node::on_address(s, home, Ipv4Addr::LOCALHOST).await
    }
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn paired_transfer() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let a = device(tmp.path().join("a")).await?;
        let b = device(tmp.path().join("b")).await?;
        let invite = a.command(json!({"op":"invite"})).await?;
        let pairing = tokio::spawn({
            let b = b.clone();
            async move { b.command(json!({"op":"pair","invite":invite})).await }
        });
        timeout(Duration::from_secs(5), async {
            while a.state.lock().unwrap().pending.is_none() {
                sleep(Duration::from_millis(10)).await;
            }
        })
        .await?;
        assert!(a.lease(b.id).is_err());
        a.command(json!({"op":"approve","peer":b.id.to_string()}))
            .await?;
        pairing.await??;
        assert!(a.state.lock().unwrap().hints.contains_key(&b.id));
        let root = tmp.path().join("shared");
        fs::create_dir(&root)?;
        for (sender, receiver) in [(&a, &b), (&b, &a)] {
            let peer = sender.id.to_string();
            let payload = vec![peer.as_bytes()[0]; 128 * 1024 + 5];
            fs::write(root.join("hello"), &payload)?;
            let list = json!({"op":"list","peer":peer,"path":""});
            assert!(receiver.command(list.clone()).await.is_err());
            sender
                .command(json!({"op":"share","peer":receiver.id.to_string(),"path":root}))
                .await?;
            assert_eq!(receiver.command(list).await?[0]["name"], "hello");
            let result = timeout(
                Duration::from_secs(15),
                receiver.download(sender.id, "hello"),
            )
            .await??;
            assert_eq!(fs::read(result["destination"].as_str().unwrap())?, payload);
            assert!(receiver.download(sender.id, "hello").await.is_err());
        }
        // Interrupt the first blob stream and require a non-empty partial cache.
        let large = vec![42; 8 * 1024 * 1024];
        fs::write(root.join("large"), &large)?;
        let (conn, meta) = b
            .trusted(a.id, json!({"op":"get","path":"large"}), WAIT)
            .await?;
        let hash: Hash = field(&meta, "hash")?.parse()?;
        let size = large.len() as u64;
        let interrupt = files::receive(&b.store, conn.clone(), hash, size, |n| {
            if n >= 256 * 1024 {
                conn.close(1u32.into(), b"interrupt");
            }
        })
        .await;
        assert!(interrupt.is_err());
        let have = b.store.remote().local(hash).await?.local_bytes();
        assert!(have > 0 && have < size, "partial bytes {have}");
        let result = b.download(a.id, "large").await?;
        assert_eq!(fs::read(result["destination"].as_str().unwrap())?, large);
        let lease = a.lease(b.id)?;
        a.command(json!({"op":"revoke","peer":b.id.to_string()}))
            .await?;
        assert!(lease.is_cancelled() && a.lease(b.id).is_err());
        for n in [a, b] {
            n.endpoint().close().await;
            n.store.shutdown().await?;
        }
        Ok(())
    }
}

#[cfg(test)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn admin_isolation() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let a = tests::device(tmp.path().join("a")).await?;
    let b = tests::device(tmp.path().join("b")).await?;
    let password = iroh::SecretKey::generate().public().to_string();
    {
        let mut state = a.state.lock().unwrap();
        let s = &mut state.session;
        assert!(s.authenticate("setup", "short", "").is_err());
        let code = s.authenticate("setup", &password, "")?.unwrap();
        assert!(s.authenticate("setup", &password, "").is_err());
        assert!(s.authenticate("login", "wrong", "").is_err());
        s.authenticate("recover", &password, &code)?;
        assert!(s.authenticate("recover", &password, &code).is_err());
        s.authenticate("login", &password, "")?;
    }
    a.remember(b.id)?;
    b.remember(a.id)?;
    b.hint(a.id, a.address());
    let peer = b.id.to_string();
    a.command(json!({"op":"share","peer":peer,"workspace":true,"confirm":true}))
        .await?;
    b.trusted(a.id, json!({"op":"list","path":""}), WAIT)
        .await?;
    let token = a.lease(b.id)?;
    a.command(json!({"op":"role","peer":peer,"role":"support","confirm":true}))
        .await?;
    assert!(token.is_cancelled());
    for op in [
        "role",
        "state",
        "permission",
        "cloudList",
        "list",
        "info",
        "note",
        "input",
        "apps",
        "clip",
        "mediaRequest",
        "localPackage",
        "phoneDraft",
        "phoneDecision",
        "migration",
        "alertCounts",
        "profiles",
        "history",
        "download",
        "vault",
        "view",
    ] {
        assert!(
            b.trusted(
                a.id,
                json!({"op":op,"admin":true,"role":"owner","peer":a.id.to_string(),"path":""}),
                WAIT
            )
            .await
            .is_err(),
            "{op}"
        );
    }
    assert!(
        a.command(json!({"op":"permission","peer":peer,"kind":"cloud","enabled":true}))
            .await
            .is_err()
    );
    assert!(a.start_screen(b.id).is_err());
    a.command(json!({"op":"network","offline":true})).await?;
    assert!(a.state.lock().unwrap().session.support(b.id));
    for n in [a, b] {
        n.endpoint().close().await;
        n.store.shutdown().await?;
    }
    Ok(())
}

#[cfg(test)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn private_notices() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let a = tests::device(tmp.path().join("a")).await?;
    let b = tests::device(tmp.path().join("b")).await?;
    a.remember(b.id)?;
    b.remember(a.id)?;
    b.hint(a.id, a.address());
    let message = json!({"op":"note","kind":"Güvenlik","text":"Deneme"});
    assert!(b.trusted(a.id, message.clone(), WAIT).await.is_err());
    let mut grant =
        json!({"op":"permission","peer":b.id.to_string(),"kind":"notes","enabled":true});
    a.command(grant.clone()).await?;
    b.trusted(a.id, message.clone(), WAIT).await?;
    grant["enabled"] = json!(false);
    a.command(grant).await?;
    assert!(b.trusted(a.id, message, WAIT).await.is_err());
    assert!(
        b.trusted(a.id, json!({"op":"clearNotes"}), WAIT)
            .await
            .is_err()
    );
    {
        let mut s = a.state.lock().unwrap();
        assert_eq!(s.notifications.len(), 3);
        assert_eq!(s.notifications[1]["kind"], "İleti");
        for _ in 0..60 {
            s.notice(a.id, "Aktarım", "Tamamlandı");
        }
        assert_eq!(s.notifications.len(), 50);
    }
    a.command(json!({"op":"readNotes"})).await?;
    assert!(
        a.state
            .lock()
            .unwrap()
            .notifications
            .iter()
            .all(|n| n["read"] == true)
    );
    a.command(json!({"op":"clearNotes"})).await?;
    assert!(a.state.lock().unwrap().notifications.is_empty());
    for n in [a, b] {
        n.endpoint().close().await;
        n.store.shutdown().await?;
    }
    Ok(())
}
