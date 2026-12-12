//! Crash-safe, single writer transfer journal. No credentials or absolute target paths.
use super::*;
use serde::{Deserialize, Serialize};
use std::{fs, io::Write};

pub(super) fn now() -> u64 {
    std::time::UNIX_EPOCH
        .elapsed()
        .unwrap_or_default()
        .as_secs()
}
pub(super) fn save(path: &std::path::Path, data: &impl Serialize) -> Result<()> {
    let dir = path.parent().context("Kayıt dizini yok")?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    serde_json::to_writer(&mut tmp, data)?;
    tmp.flush()?;
    tmp.as_file().sync_all()?;
    tmp.persist(path)?;
    #[cfg(unix)]
    fs::File::open(dir)?.sync_all()?;
    Ok(())
}
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub(super) enum Status {
    Waiting,
    Running,
    Paused,
    Cancelled,
    Done,
    Failed,
}
#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Job {
    pub id: u64,
    pub peer: String,
    pub path: String,
    pub source: String,
    pub name: String,
    pub status: Status,
    pub hash: Option<String>,
    pub bytes: Option<u64>,
    #[serde(default)]
    pub stamp: Option<String>,
    #[serde(default)]
    pub tree: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub batch: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modified: Option<String>,
    pub updated: u64,
    pub error: Option<String>,
}
#[derive(Serialize, Deserialize, Clone)]
struct Journal {
    version: u8,
    seq: u64,
    jobs: Vec<Job>,
}
pub(super) struct Queue {
    file: PathBuf,
    data: Mutex<Journal>,
    pub changed: tokio::sync::Notify,
    pub wake: tokio::sync::Notify,
}
impl Queue {
    pub fn open(home: &std::path::Path) -> Result<Self> {
        let file = home.join("jobs.json");
        let mut data: Journal = if file.try_exists()? {
            serde_json::from_reader(fs::File::open(&file)?)?
        } else {
            Journal {
                version: 1,
                seq: 0,
                jobs: vec![],
            }
        };
        ensure!(data.version == 1, "Kuyruk sürümü desteklenmiyor");
        for job in &mut data.jobs {
            files::filename(&job.name)?;
            job.peer.parse::<EndpointId>()?;
            for part in job.path.split('/') {
                files::filename(part)?;
            }
            ensure!(
                matches!(job.source.as_str(), "get" | "mirrorGet" | "cloudGet"),
                "Geçersiz kaynak"
            );
            ensure!(!job.tree || job.source == "get", "Geçersiz ağaç");
            ensure!(
                job.batch.is_none() || job.tree && job.stamp.is_some() && job.bytes.is_some(),
                "Eksik taşıma kaydı"
            );
            if job.source == "get"
                && job.stamp.is_none()
                && job.hash.is_none()
                && !matches!(job.status, Status::Done | Status::Cancelled)
            {
                // Legacy metadata cannot prove which root the user selected.
                job.status = Status::Cancelled;
                job.error = Some("Eski paylaşım doğrulanamıyor. Dosyayı yeniden seçin.".into());
            }
            if job.status == Status::Running {
                job.status = Status::Waiting;
            }
        }
        Ok(Self {
            file,
            data: Mutex::new(data),
            changed: Default::default(),
            wake: Default::default(),
        })
    }
    fn edit<T>(&self, op: impl FnOnce(&mut Journal) -> Result<T>) -> Result<T> {
        let mut lock = self.data.lock().unwrap();
        let mut next = lock.clone();
        let result = op(&mut next)?;
        save(&self.file, &next)?;
        *lock = next;
        self.changed.notify_one();
        self.wake.notify_one();
        Ok(result)
    }
    pub fn add(
        &self,
        peer: EndpointId,
        path: &str,
        source: &str,
        name: &str,
        epoch: Option<&str>,
    ) -> Result<u64> {
        self.add_pinned(peer, path, source, name, epoch, None)
    }
    pub(super) fn add_pinned(
        &self,
        peer: EndpointId,
        path: &str,
        source: &str,
        name: &str,
        epoch: Option<&str>,
        pin: Option<(Hash, u64)>,
    ) -> Result<u64> {
        files::filename(name)?;
        for p in path.split('/') {
            files::filename(p)?;
        }
        ensure!(matches!(source, "get" | "cloudGet"), "Kaynak türü");
        ensure!(
            (source == "get") == epoch.is_some(),
            "Paylaşım kimliği gerekli"
        );
        self.edit(|q| {
            let peer = peer.to_string();
            ensure!(
                !q.jobs.iter().any(|j| j.peer == peer
                    && !j.tree
                    && j.source != "mirrorGet"
                    && j.name == name
                    && !matches!(j.status, Status::Done | Status::Cancelled)),
                "Aynı hedef kuyrukta"
            );
            q.seq = q.seq.checked_add(1).context("Kuyruk dolu")?;
            q.jobs.push(Job {
                id: q.seq,
                peer,
                path: path.into(),
                source: source.into(),
                name: name.into(),
                status: Status::Waiting,
                hash: pin.map(|(hash, _)| hash.to_hex()),
                bytes: pin.map(|(_, bytes)| bytes),
                stamp: epoch.map(str::to_owned),
                tree: false,
                batch: None,
                modified: None,
                updated: now(),
                error: None,
            });
            Ok(q.seq)
        })
    }
    pub fn tree(
        &self,
        id: EndpointId,
        rows: &[Value],
        epoch: &str,
        migration: bool,
    ) -> Result<(usize, Option<u64>)> {
        let peer = id.to_string();
        self.edit(|q| {
            let batch = if migration {
                Some(q.seq.checked_add(1).context("Kuyruk dolu")?)
            } else {
                None
            };
            let mut count = 0;
            let mut active: std::collections::HashSet<String> = q
                .jobs
                .iter()
                .filter(|j| {
                    j.peer == peer
                        && j.tree
                        && !matches!(j.status, Status::Done | Status::Cancelled)
                })
                .map(|j| j.path.clone())
                .collect();
            for row in rows {
                let path = field(row, "path")?;
                for part in path.split('/') {
                    files::filename(part)?;
                }
                if !active.insert(path.to_owned()) {
                    ensure!(!migration, "Bu klasörde bekleyen aktarım var");
                    continue;
                }
                let name = path.rsplit('/').next().context("Dosya adı")?.to_owned();
                q.seq = q.seq.checked_add(1).context("Kuyruk dolu")?;
                q.jobs.push(Job {
                    id: q.seq,
                    peer: peer.clone(),
                    path: path.into(),
                    name,
                    stamp: Some(epoch.into()),
                    tree: true,
                    batch,
                    modified: if migration {
                        row["modified"].as_str().map(str::to_owned)
                    } else {
                        None
                    },
                    source: "get".into(),
                    status: Status::Waiting,
                    hash: None,
                    bytes: if migration {
                        Some(row["bytes"].as_u64().context("Boyut yok")?)
                    } else {
                        None
                    },
                    error: None,
                    updated: now(),
                });
                count += 1;
            }
            Ok((count, batch))
        })
    }
    pub fn revoke(&self, id: EndpointId) -> Result<()> {
        let peer = id.to_string();
        self.edit(|q| {
            for j in &mut q.jobs {
                if j.peer == peer && j.status != Status::Done {
                    j.status = Status::Cancelled;
                }
            }
            Ok(())
        })
    }
    pub fn mirror(&self, id: EndpointId, changes: BTreeMap<String, String>) -> Result<usize> {
        let peer = id.to_string();
        self.edit(|q| {
            let mut added = 0;
            for (path, stamp) in changes {
                if q.jobs
                    .iter()
                    .rev()
                    .find(|j| j.peer == peer && j.path == path && j.source == "mirrorGet")
                    .is_some_and(|j| {
                        j.stamp.as_ref() == Some(&stamp)
                            || !matches!(
                                j.status,
                                Status::Cancelled | Status::Done | Status::Failed
                            )
                    })
                {
                    continue;
                }
                let name = path.rsplit('/').next().context("Ad yok")?.to_owned();
                files::filename(&name)?;
                q.seq = q.seq.checked_add(1).context("Kuyruk dolu")?;
                q.jobs.push(Job {
                    id: q.seq,
                    peer: peer.clone(),
                    path,
                    name,
                    stamp: Some(stamp),
                    tree: false,
                    batch: None,
                    modified: None,
                    source: "mirrorGet".into(),
                    status: Status::Waiting,
                    hash: None,
                    bytes: None,
                    error: None,
                    updated: now(),
                });
                added += 1;
            }
            Ok(added)
        })
    }
    pub fn update(&self, id: u64, change: impl FnOnce(&mut Job) -> Result<()>) -> Result<()> {
        self.edit(|q| {
            let j = q
                .jobs
                .iter_mut()
                .find(|j| j.id == id)
                .context("Kayıt yok")?;
            change(j)?;
            j.updated = now();
            Ok(())
        })
    }
    pub fn pin(&self, id: u64, hash: Hash, bytes: u64) -> Result<()> {
        self.update(id, |j| {
            ensure!(j.status == Status::Running, "İşlem durdu");
            ensure!(
                j.hash.get_or_insert(hash.to_hex()) == &hash.to_hex()
                    && *j.bytes.get_or_insert(bytes) == bytes,
                "Kaynak değişti"
            );
            Ok(())
        })
    }
    pub fn waiting(&self) -> std::collections::BTreeSet<EndpointId> {
        self.data
            .lock()
            .unwrap()
            .jobs
            .iter()
            .filter(|j| j.status == Status::Waiting)
            .filter_map(|j| j.peer.parse().ok())
            .collect()
    }
    pub fn migrations(&self) -> Value {
        let data = self.data.lock().unwrap();
        let mut stats = BTreeMap::new();
        for j in data.jobs.iter().rev() {
            let Some(batch) = j.batch else { continue };
            if stats.len() == 20 && !stats.contains_key(&batch) {
                break;
            }
            let entry = stats
                .entry(batch)
                .or_insert((&j.peer, 0usize, 0usize, 0usize, 0usize));
            entry.1 += 1;
            match j.status {
                Status::Done => entry.2 += 1,
                Status::Failed => entry.3 += 1,
                Status::Cancelled => entry.4 += 1,
                _ => {}
            }
        }
        Value::Array(stats.into_iter().rev().map(|(id,(peer,total,done,failed,cancelled))|json!({"id":id,"peer":peer,"total":total,"done":done,"failed":failed,"cancelled":cancelled})).collect())
    }
    pub fn snapshot(&self) -> Vec<Job> {
        self.data.lock().unwrap().jobs.clone()
    }
    fn active(&self, id: u64) -> bool {
        self.data
            .lock()
            .unwrap()
            .jobs
            .iter()
            .any(|j| j.id == id && j.status == Status::Running)
    }
    pub fn control(&self, id: u64, action: &str) -> Result<()> {
        self.update(id, |j| {
            j.status = match (action, &j.status) {
                ("pause", Status::Waiting | Status::Running) => Status::Paused,
                ("resume", Status::Paused | Status::Failed) => Status::Waiting,
                ("cancel", Status::Waiting | Status::Paused | Status::Running | Status::Failed) => {
                    Status::Cancelled
                }
                _ => bail!("Bu durum için işlem geçersiz"),
            };
            j.error = None;
            Ok(())
        })
    }
}
impl Node {
    pub(super) async fn worker(self: Arc<Self>) {
        loop {
            if !self.announcing() || self.queue.waiting().is_empty() {
                self.queue.wake.notified().await;
                continue;
            }
            let next = self.queue.snapshot().into_iter().find(|j| {
                if j.status != Status::Waiting || !self.automation.allows(j) {
                    return false;
                }
                let Ok(peer) = j.peer.parse::<EndpointId>() else {
                    return false;
                };
                self.state
                    .lock()
                    .unwrap()
                    .access
                    .get(&peer)
                    .is_some_and(was_seen)
            });
            if let Some(job) = next
                && let Ok(peer) = job.peer.parse()
                && self
                    .queue
                    .update(job.id, |j| {
                        ensure!(j.status == Status::Waiting, "Durum değişti");
                        j.status = Status::Running;
                        Ok(())
                    })
                    .is_ok()
            {
                let id = job.id;
                let stop = async {
                    while self.queue.active(id) && self.automation.allows(&job) {
                        tokio::select! {_=self.queue.wake.notified()=>{},_=sleep(Duration::from_secs(10))=>{}}
                    }
                };
                let result = tokio::select! {biased;
                    _=stop=>{
                        let _=self.store.sync_db().await;
                        self.state.lock().unwrap().transfer=Value::Null;
                        let _=self.queue.update(id,|j|{if j.status==Status::Running{j.status=Status::Waiting;}Ok(())});
                        continue
                    },
                    result=self.fetch_job(peer,&job.path,Some(&job))=>result
                };
                let warning = if let Ok(ref result) = result
                    && self.queue.active(id)
                {
                    field(result, "hash")
                        .and_then(|hash| self.merge_download(&job, hash))
                        .err()
                        .map(|e| e.to_string())
                } else {
                    None
                };
                let online = self
                    .state
                    .lock()
                    .unwrap()
                    .access
                    .get(&peer)
                    .is_some_and(was_seen);
                let mut notice = None;
                if self
                    .queue
                    .update(id, |j| {
                        if j.status == Status::Running {
                            match result {
                                Ok(_) => {
                                    j.status = Status::Done;
                                    notice = Some(if warning.is_some() {
                                        "Dosya alındı, eşitlemeyi kontrol edin"
                                    } else {
                                        "Dosya doğrulandı ve alındı"
                                    });
                                    j.error = warning;
                                }
                                Err(e) => {
                                    j.status = if online {
                                        notice = Some("Aktarım başarısız");
                                        Status::Failed
                                    } else {
                                        Status::Waiting
                                    };
                                    j.error = Some(e.to_string());
                                }
                            }
                        }
                        Ok(())
                    })
                    .is_err()
                {
                    return;
                }
                if let Some(text) = notice {
                    self.state.lock().unwrap().notice(peer, "Aktarım", text);
                }
                continue;
            }
            tokio::select! {_=self.queue.wake.notified()=>{},_=sleep(Duration::from_secs(5))=>{}}
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn durable_pause_and_pin() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let q = Queue::open(tmp.path())?;
        let id = q.add(
            iroh::SecretKey::generate().public(),
            "x/a",
            "get",
            "a",
            Some("epoch"),
        )?;
        q.update(id, |j| {
            j.status = Status::Running;
            Ok(())
        })?;
        q.pin(id, Hash::new("abc"), 3)?;
        let q = Queue::open(tmp.path())?;
        assert_eq!(q.snapshot()[0].status, Status::Waiting);
        q.control(id, "pause")?;
        let q = Queue::open(tmp.path())?;
        assert_eq!(q.snapshot()[0].status, Status::Paused);
        q.control(id, "resume")?;
        q.update(id, |j| {
            j.status = Status::Running;
            Ok(())
        })?;
        assert!(q.pin(id, Hash::new("xyz"), 3).is_err());
        q.control(id, "cancel")?;
        assert!(q.control(id, "resume").is_err());
        Ok(())
    }
}

#[cfg(test)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn foreground_queue_boundary() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let a = super::tests::device(tmp.path().join("a")).await?;
    let b = super::tests::device(tmp.path().join("b")).await?;
    a.remember(b.id)?;
    b.remember(a.id)?;
    let root = tmp.path().join("source");
    fs::create_dir(&root)?;
    for file in ["first", "second"] {
        fs::write(root.join(file), file)?;
    }
    b.command(json!({"op":"share","peer":a.id.to_string(),"path":root}))
        .await?;
    let epoch = b.state.lock().unwrap().access[&a.id].share_epoch.clone();
    // No path initially. Hold the first transfer in the fetch/retry phase.
    a.queue.add(b.id, "first", "get", "first", Some(&epoch))?;
    timeout(Duration::from_secs(3), async {
        while a.state.lock().unwrap().transfer.is_null() {
            sleep(Duration::from_millis(10)).await;
        }
    })
    .await?;
    a.command(json!({"op":"visibility","visible":false}))
        .await?;
    a.queue.add(b.id, "second", "get", "second", Some(&epoch))?;
    a.hint(b.id, b.address());
    for i in 0..2 {
        timeout(Duration::from_secs(8), async {
            while a.queue.snapshot()[i].status != Status::Done {
                sleep(Duration::from_millis(15)).await;
            }
        })
        .await?;
        if i == 0 {
            assert_eq!(a.queue.snapshot()[1].status, Status::Waiting);
            a.command(json!({"op":"visibility","visible":true})).await?;
        }
    }
    for file in ["first", "second"] {
        assert_eq!(
            fs::read_to_string(a.home.join("inbox").join(b.id.to_string()).join(file))?,
            file
        );
    }
    for n in [a, b] {
        n.endpoint().close().await;
        n.store.shutdown().await?;
    }
    Ok(())
}

#[cfg(test)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn stale_share() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let a = super::tests::device(dir.path().join("client")).await?;
    let b = super::tests::device(dir.path().join("host")).await?;
    a.remember(b.id)?;
    b.remember(a.id)?;
    a.hint(b.id, b.address());
    let share = |name: &str| {
        b.command(json!({"op":"share","peer":a.id.to_string(),"path":dir.path().join(name)}))
    };
    for name in ["first", "second"] {
        fs::create_dir(dir.path().join(name))?;
        fs::write(dir.path().join(name).join("same.txt"), name)?;
    }
    share("first").await?;
    let old = a
        .command(json!({"op":"browse","peer":b.id.to_string(),"path":""}))
        .await?;
    a.command(json!({"op":"visibility","visible":false}))
        .await?;
    a.command(
        json!({"op":"enqueue","peer":b.id.to_string(),"path":"same.txt","epoch":old["epoch"]}),
    )
    .await?;
    let job = Queue::open(&a.home)?.snapshot().remove(0);
    assert_eq!(job.stamp, old["epoch"].as_str().map(str::to_owned));
    share("second").await?;
    let error = a.fetch_job(b.id, &job.path, Some(&job)).await.unwrap_err();
    assert!(error.to_string().contains("Paylaşım değişti"));
    assert!(
        !a.home
            .join("inbox")
            .join(b.id.to_string())
            .join("same.txt")
            .exists()
    );
    assert!(
        a.command(json!({"op":"tree","peer":b.id.to_string(),"path":"","epoch":old["epoch"]}))
            .await
            .is_err()
    );
    for n in [a, b] {
        n.endpoint().close().await;
        n.store.shutdown().await?;
    }
    Ok(())
}

#[test]
fn legacy_queue_scope() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let queue = Queue::open(dir.path())?;
    let peer = iroh::SecretKey::generate().public();
    let first = queue.add(peer, "a", "get", "a", Some("old"))?;
    let pinned = queue.add(peer, "b", "get", "b", Some("old"))?;
    queue.add(peer, "c", "cloudGet", "c", None)?;
    queue.update(first, |j| {
        j.stamp = None;
        Ok(())
    })?;
    queue.update(pinned, |j| {
        j.stamp = None;
        j.hash = Some(Hash::new("b").to_hex());
        j.bytes = Some(1);
        Ok(())
    })?;
    let queue = Queue::open(dir.path())?;
    let rows = queue.snapshot();
    assert_eq!(rows[0].status, Status::Cancelled);
    assert_eq!(rows[1].status, Status::Waiting);
    assert_eq!(rows[2].status, Status::Waiting);
    Ok(())
}
