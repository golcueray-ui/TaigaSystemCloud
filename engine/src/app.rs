mod jobs;
mod library;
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
    lease: CancellationToken,
    root: Option<Arc<files::Share>>,
    edit: bool,
    last_seen: Option<Instant>,
}
impl Default for Access {
    fn default() -> Self {
        Self {
            lease: CancellationToken::new(),
            root: None,
            edit: false,
            last_seen: None,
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
}
pub struct Node {
    pub id: EndpointId,
    pub addr: SocketAddrV4,
    endpoint: Endpoint,
    state: Mutex<State>,
    home: PathBuf,
    store: FsStore,
    downloads: Semaphore,
    edits: Mutex<()>,
    queue: jobs::Queue,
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
    pub async fn start(session: Session, home: PathBuf) -> Result<Arc<Self>> {
        Self::on_address(session, home, discovery::address()?).await
    }
    async fn on_address(
        session: Session,
        home: PathBuf,
        ip: std::net::Ipv4Addr,
    ) -> Result<Arc<Self>> {
        let endpoint = Endpoint::builder(presets::Minimal)
            .clear_ip_transports()
            .clear_relay_transports()
            .clear_address_lookup()
            .secret_key(session.key().clone())
            .bind_addr(SocketAddrV4::new(ip, 0))?
            .alpns(vec![ALPN.to_vec()])
            .bind()
            .await?;
        let addr = endpoint
            .bound_sockets()
            .into_iter()
            .find_map(|a| {
                if let SocketAddr::V4(v) = a {
                    Some(v)
                } else {
                    None
                }
            })
            .context("LAN adresi yok")?;
        let home = home.canonicalize()?;
        let access = session.peers().map(|id| (id, Access::default())).collect();
        let store = FsStore::load(home.join("cache")).await?;
        let node = Arc::new(Self {
            id: session.id(),
            addr,
            endpoint,
            home: home.clone(),
            store,
            downloads: Semaphore::new(1),
            edits: Mutex::new(()),
            queue: jobs::Queue::open(&home)?,
            state: Mutex::new(State {
                session,
                access,
                hints: BTreeMap::new(),
                gate: Gate::default(),
                pending: None,
                transfer: Value::Null,
                discovering: true,
            }),
        });
        if ip.is_private() {
            let n = node.clone();
            tokio::spawn(async move {
                if discovery::run(n.clone()).await.is_err() {
                    n.state.lock().unwrap().discovering = false;
                }
            });
        }
        tokio::spawn(node.clone().accept());
        tokio::spawn(node.clone().reconnect());
        tokio::spawn(node.clone().worker());
        Ok(node)
    }
    pub fn beacon(&self) -> String {
        crate::discovery::sign(self.state.lock().unwrap().session.key(), self.addr)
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
        s.session.require(id)?;
        Ok(s.access.get(&id).context("Yetki yok")?.lease.clone())
    }
    fn seen(&self, id: EndpointId) {
        if let Some(a) = self.state.lock().unwrap().access.get_mut(&id) {
            a.last_seen = Some(Instant::now());
        }
    }
    fn remember(&self, id: EndpointId) -> Result<()> {
        let mut s = self.state.lock().unwrap();
        s.session.remember(id)?;
        s.access.entry(id).or_default().last_seen = Some(Instant::now());
        Ok(())
    }
    async fn accept(self: Arc<Self>) {
        let slots = Arc::new(Semaphore::new(8));
        while let Some(incoming) = self.endpoint.accept().await {
            let IncomingAddr::Ip(SocketAddr::V4(source)) = incoming.remote_addr() else {
                continue;
            };
            if !crate::local(*source.ip()) {
                continue;
            }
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
    async fn serve(&self, conn: Connection, source: SocketAddrV4) -> Result<()> {
        let id = conn.remote_id();
        let (mut tx, mut rx) = timeout(WAIT, conn.accept_bi()).await??;
        let req: Value = serde_json::from_slice(&timeout(WAIT, rx.read_to_end(8192)).await??)?;
        let op = field(&req, "op")?;
        if op == "pair" {
            let (send, recv) = oneshot::channel();
            let deadline = {
                let mut s = self.state.lock().unwrap();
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
        let token = self.lease(id)?;
        self.seen(id);
        let work = async {
            let value = if op == "ping" {
                json!(true)
            } else {
                let root = self
                    .state
                    .lock()
                    .unwrap()
                    .access
                    .get(&id)
                    .and_then(|a| a.root.clone())
                    .context("Paylaşım izni yok")?;
                let path = field(&req, "path")?;
                match op {
                    "list" => root.list(path)?,
                    "edit" => self.remote_edit(id, &req)?,
                    "preview" => {
                        root.check(path)?;
                        library::preview(&root.dir, path)?
                    }
                    "get" => {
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
        addr: SocketAddrV4,
        msg: Value,
        wait: Duration,
    ) -> Result<(Connection, Value)> {
        ensure!(
            crate::local(*addr.ip()) && addr.port() != 0 && id != self.id,
            "Adres geçersiz"
        );
        let remote = EndpointAddr::new(id).with_ip_addr(addr.into());
        let conn = timeout(WAIT, self.endpoint.connect(remote, ALPN)).await??;
        ensure!(conn.remote_id() == id, "Kimlik uyuşmuyor");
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
        let addr = self
            .state
            .lock()
            .unwrap()
            .hints
            .get(&id)
            .map(|v| v.0)
            .context("Cihaz bulunamadı")?;
        tokio::select! {biased;
            _=token.cancelled()=>bail!("İzin iptal edildi"),
            response=self.request(id,addr,request,wait)=>{let pair=response?;self.seen(id);Ok(pair)}
        }
    }

    async fn reconnect(self: Arc<Self>) {
        loop {
            let ids: Vec<_> = {
                let s = self.state.lock().unwrap();
                s.access
                    .keys()
                    .filter(|id| s.hints.contains_key(*id))
                    .copied()
                    .collect()
            };
            for id in ids {
                if let Ok((conn, _)) = self.trusted(id, json!({"op":"ping"}), WAIT).await {
                    conn.close(0u32.into(), b"ok");
                }
            }
            sleep(Duration::from_secs(15)).await;
        }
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
        let inbox = self.home.join("inbox").join(id.to_string());
        std::fs::create_dir_all(&inbox)?;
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
                        json!({"op":job.map_or("get",|j|j.source.as_str()),"path":path}),
                        Duration::from_secs(600),
                    )
                    .await;
                let Ok((conn, meta)) = response else { continue };
                let hash: Hash = field(&meta, "hash")?.parse()?;
                let bytes = meta["bytes"].as_u64().context("Boyut yok")?;
                ensure!(
                    *initial.get_or_insert((hash, bytes)) == (hash, bytes),
                    "Kaynak değişti"
                );
                if let Some(job) = job {
                    self.queue.pin(job.id, hash, bytes)?;
                }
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

    pub async fn command(&self, msg: Value) -> Result<Value> {
        let op = field(&msg, "op")?;
        let peer = || -> Result<EndpointId> { Ok(field(&msg, "peer")?.parse()?) };
        match op {
            "local" => self.local_file(&msg),
            "edit" | "preview" => {
                let (_, v) = self.trusted(peer()?, msg, WAIT).await?;
                Ok(v)
            }
            "jobs" => Ok(json!(self.queue.snapshot())),
            "enqueue" => {
                let id = peer()?;
                self.lease(id)?;
                let path = field(&msg, "path")?;
                let name = msg["name"]
                    .as_str()
                    .unwrap_or_else(|| path.rsplit('/').next().unwrap_or_default());
                Ok(json!(self.queue.add(
                    id,
                    path,
                    if msg["cloud"] == true {
                        "cloudGet"
                    } else {
                        "get"
                    },
                    name
                )?))
            }
            "pause" | "resume" | "cancel" => {
                self.queue
                    .control(msg["id"].as_u64().context("İş kimliği")?, op)?;
                Ok(Value::Null)
            }
            "state" => {
                let available = fs2::available_space(&self.home).ok();
                let mut s = self.state.lock().unwrap();
                if s.pending
                    .as_ref()
                    .is_some_and(|p| p.deadline <= Instant::now() || p.answer.is_closed())
                {
                    s.pending = None;
                }
                let peers:Vec<_>=s.access.iter().map(|(id,a)|json!({"id":id.to_string(),"online":was_seen(a),"sharing":a.root.is_some(),"edit":a.edit})).collect();
                let nearby: Vec<_> = s
                    .hints
                    .iter()
                    .filter(|(id, (_, t))| elapsed(*t) && !s.access.contains_key(*id))
                    .map(|(id, _)| id.to_string())
                    .collect();
                Ok(
                    json!({"id":self.id.to_string(),"peers":peers,"nearby":nearby,"free":available,"transfer":s.transfer,
                    "pending":s.pending.as_ref().map(|p|p.peer.to_string()),"discovery":s.discovering}),
                )
            }
            "invite" => {
                let mut s = self.state.lock().unwrap();
                let invite = Invite::issue(s.session.key(), self.addr)?;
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
                        invite.address,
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
                Ok(Value::Null)
            }
            "share" => {
                let id = peer()?;
                let mut s = self.state.lock().unwrap();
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
    async fn device(home: PathBuf) -> Result<Arc<Node>> {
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
            n.endpoint.close().await;
            n.store.shutdown().await?;
        }
        Ok(())
    }
}
