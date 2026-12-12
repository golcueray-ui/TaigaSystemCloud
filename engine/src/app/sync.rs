//! Versioned one-way workspace pulls. Deletions never propagate, even after a rescan.
use super::*;
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Clone, Serialize, Deserialize, Default)]
struct Rule {
    enabled: bool,
    wifi: bool,
    charging: bool,
    media: bool,
    last: u64,
    alert: bool,
    baseline: BTreeMap<String, String>,
    #[serde(default)]
    merge: bool,
    #[serde(default)]
    rescan: bool,
    #[serde(default)]
    applied: BTreeMap<String, String>,
}
type Rules = BTreeMap<String, Rule>;
#[derive(Default)]
struct Power {
    sampled: Option<Instant>,
    temperature: Option<i64>,
    thermal: Option<u64>,
    wifi: bool,
    charging: bool,
    battery: Option<u64>,
    memory: Option<u64>,
    available: Option<u64>,
}
impl Power {
    fn permits(&self, r: &Rule) -> bool {
        if !r.enabled || r.alert {
            return false;
        }
        if self.sampled.is_some_and(elapsed)
            && (self.thermal.is_some_and(|n| n >= 3) || self.temperature.is_some_and(|t| t >= 400))
        {
            return false;
        }
        if cfg!(target_os = "android") || r.wifi || r.charging {
            if !self.sampled.is_some_and(elapsed) {
                return false;
            }
            if r.wifi && !self.wifi || r.charging && !self.charging {
                return false;
            }
            if !self.charging && self.battery.is_none_or(|n| n < 20) {
                return false;
            }
        }
        true
    }
}
pub(super) struct Automation {
    file: PathBuf,
    rules: Mutex<Rules>,
    power: Mutex<Power>,
    scan: Semaphore,
}
impl Automation {
    pub fn open(home: &Path) -> Result<Self> {
        let file = home.join("mirrors-v1.json");
        let rules = if file.try_exists()? {
            serde_json::from_reader(fs::File::open(&file)?)?
        } else {
            Rules::new()
        };
        Ok(Self {
            file,
            rules: Mutex::new(rules),
            power: Mutex::default(),
            scan: Semaphore::new(1),
        })
    }
    fn edit(&self, f: impl FnOnce(&mut Rules) -> Result<()>) -> Result<()> {
        let mut lock = self.rules.lock().unwrap();
        let mut next = lock.clone();
        f(&mut next)?;
        jobs::save(&self.file, &next)?;
        *lock = next;
        Ok(())
    }
    pub fn forget(&self, id: EndpointId) -> Result<()> {
        self.edit(|r| {
            r.remove(&id.to_string());
            Ok(())
        })
    }
    pub fn needs_power(&self) -> bool {
        self.rules
            .lock()
            .unwrap()
            .values()
            .any(|r| r.enabled && !r.alert)
    }
    pub fn power(&self, v: &Value) {
        *self.power.lock().unwrap() = Power {
            sampled: Some(Instant::now()),
            temperature: v["temperature"]
                .as_i64()
                .filter(|t| (-500..=1000).contains(t)),
            thermal: v["thermal"].as_u64().filter(|n| *n <= 6),
            memory: v["memory"].as_u64(),
            available: v["available"].as_u64(),
            wifi: v["wifi"] == true,
            charging: v["charging"] == true,
            battery: v["battery"].as_u64().filter(|n| *n <= 100),
        };
    }
    #[cfg(not(windows))]
    pub fn health(&self) -> Value {
        let p = self.power.lock().unwrap();
        if !p.sampled.is_some_and(elapsed) {
            return Value::Null;
        }
        json!({"temperature":p.temperature,"thermal":p.thermal,"wifi":p.wifi,"battery":p.battery,"charging":p.charging,"memory":p.memory,"available":p.available})
    }
    pub fn report(&self) -> Value {
        let rules = self.rules.lock().unwrap();
        let power = self.power.lock().unwrap();
        let mut result = json!({});
        for (id, r) in &*rules {
            result[id] = json!({"enabled":r.enabled,"wifi":r.wifi,"charging":r.charging,"media":r.media,"merge":r.merge,"last":r.last,"alert":r.alert,"count":r.baseline.len(),"allowed":power.permits(r)});
        }
        result
    }
    pub fn allows(&self, j: &jobs::Job) -> bool {
        if j.source != "mirrorGet" {
            return true;
        }
        self.rules
            .lock()
            .unwrap()
            .get(&j.peer)
            .is_some_and(|r| self.power.lock().unwrap().permits(r))
    }
}
fn suspicious(old: &BTreeMap<String, String>, new: &BTreeMap<String, String>) -> bool {
    let changed = old.iter().filter(|(p, s)| new.get(*p) != Some(*s)).count();
    changed >= 25 && changed * 4 >= old.len()
}
impl Node {
    pub(super) fn merge_download(&self, j: &jobs::Job, hash: &str) -> Result<()> {
        if j.source != "mirrorGet" {
            return Ok(());
        }
        let previous = {
            let rules = self.automation.rules.lock().unwrap();
            let Some(rule) = rules
                .get(&j.peer)
                .filter(|r| r.enabled && r.merge && !r.alert)
            else {
                return Ok(());
            };
            rule.applied.get(&j.path).cloned()
        };
        self.lease(j.peer.parse()?)?;
        self.apply_version(j, hash, &j.path, previous.as_deref())?;
        self.automation.edit(|rules| {
            if let Some(rule) = rules.get_mut(&j.peer) {
                rule.applied.insert(j.path.clone(), hash.to_string());
            }
            Ok(())
        })
    }
    pub(super) fn rule(&self, id: EndpointId, v: &Value) -> Result<Value> {
        self.lease(id)?;
        self.automation.edit(|rules| {
            let r = rules.entry(id.to_string()).or_default();
            if r.alert && v["enabled"] == true {
                ensure!(
                    v["confirm"] == true,
                    "Toplu değişiklikleri önce gözden geçirin"
                );
                r.alert = false;
                r.baseline.clear();
            }
            r.enabled = v["enabled"] == true;
            if r.enabled {
                r.wifi = v["wifi"] == true;
                r.charging = v["charging"] == true;
                r.media = v["media"] == true;
                let merge = v["merge"] == true;
                if merge && !r.merge {
                    ensure!(v["confirmMerge"] == true, "Çalışma alanı için onay gerekli");
                    r.rescan = true;
                }
                r.merge = merge;
            }
            Ok(())
        })?;
        self.queue.wake.notify_one();
        self.schedule_changed.notify_one();
        Ok(Value::Null)
    }
    pub(super) async fn scan(&self, id: EndpointId) -> Result<Value> {
        let _slot = self
            .automation
            .scan
            .try_acquire()
            .context("Tarama sürüyor")?;
        let lease = self.lease(id)?;
        let key = id.to_string();
        let rule = self
            .automation
            .rules
            .lock()
            .unwrap()
            .get(&key)
            .cloned()
            .context("Kural yok")?;
        let allowed = || self.automation.power.lock().unwrap().permits(&rule);
        let mut paths = vec![String::new()];
        let mut files = BTreeMap::new();
        let mut visited = 0;
        while let Some(folder) = paths.pop() {
            visited += 1;
            ensure!(
                visited <= 256 && folder.len() < 2048,
                "Tarama sınırı aşıldı"
            );
            ensure!(
                !lease.is_cancelled() && allowed(),
                "Eşitleme koşulları sağlanmadı"
            );
            let (_, list) = self
                .trusted(id, json!({"op":"mirrorList","path":folder}), WAIT)
                .await?;
            for entry in list.as_array().context("Geçersiz liste")? {
                let name = field(entry, "name")?;
                files::filename(name)?;
                let path = if folder.is_empty() {
                    name.to_owned()
                } else {
                    format!("{folder}/{name}")
                };
                if entry["folder"] == true {
                    ensure!(paths.len() < 256, "Çok fazla klasör");
                    paths.push(path);
                } else {
                    let ext = name
                        .rsplit('.')
                        .next()
                        .unwrap_or_default()
                        .to_ascii_lowercase();
                    if rule.media
                        && !matches!(
                            ext.as_str(),
                            "jpg" | "png" | "heic" | "jpeg" | "mov" | "mp4" | "webp" | "mkv"
                        )
                    {
                        continue;
                    }
                    let stamp = format!(
                        "{}:{}",
                        field(entry, "modified")?,
                        entry["bytes"].as_u64().context("Boyut yok")?
                    );
                    ensure!(
                        files.len() < 4096 && files.insert(path, stamp).is_none(),
                        "Tarama sınırı veya yinelenen ad"
                    );
                }
            }
        }
        let mut added = 0;
        self.automation.edit(|rules| {
            let r = rules.get_mut(&key).context("Kural silindi")?;
            ensure!(
                !lease.is_cancelled()
                    && r.enabled
                    && r.media == rule.media
                    && r.merge == rule.merge
                    && self.automation.power.lock().unwrap().permits(r),
                "Kural değişti"
            );
            if suspicious(&r.baseline, &files) {
                r.enabled = false;
                r.alert = true;
            } else {
                if r.baseline != files || r.rescan {
                    let changes = files
                        .iter()
                        .filter(|(p, s)| r.rescan || r.baseline.get(*p) != Some(*s))
                        .map(|(p, s)| {
                            (
                                p.clone(),
                                if r.merge {
                                    format!("apply:{s}")
                                } else {
                                    s.clone()
                                },
                            )
                        })
                        .collect();
                    added = self.queue.mirror(id, changes)?;
                    r.rescan = false;
                }
                r.baseline = files;
                r.last = jobs::now();
            }
            Ok(())
        })?;
        self.queue.wake.notify_one();
        Ok(json!({"added":added}))
    }
    pub(super) async fn automate(self: Arc<Self>) {
        loop {
            if !self.announcing() || !self.automation.needs_power() {
                self.schedule_changed.notified().await;
                continue;
            }
            tokio::select! {
                _ = self.schedule_changed.notified() => continue,
                _ = sleep(Duration::from_secs(60)) => {}
            }
            let rules = self.automation.report();
            for (peer, r) in rules.as_object().unwrap() {
                if r["allowed"] != true {
                    continue;
                }
                let Ok(id) = peer.parse::<EndpointId>() else {
                    continue;
                };
                if self.announcing() {
                    let _ = timeout(Duration::from_secs(90), self.scan(id)).await;
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn pull_versions() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let a = super::super::tests::device(tmp.path().join("a")).await?;
        let b = super::super::tests::device(tmp.path().join("b")).await?;
        a.remember(b.id)?;
        b.remember(a.id)?;
        a.hint(b.id, b.address());
        let enable = json!({"enabled":true,"wifi":true});
        a.rule(b.id, &enable)?;
        assert!(a.scan(b.id).await.is_err());
        a.automation.power(&json!({"wifi":true,"battery":10}));
        assert!(a.scan(b.id).await.is_err());
        a.automation.power(&json!({"wifi":true,"battery":88}));
        assert!(a.scan(b.id).await.is_err());
        b.command(
            json!({"op":"permission","kind":"mirror","peer":a.id.to_string(),"enabled":true}),
        )
        .await?;
        let file = b.home.join("workspace/docs/file.txt");
        fs::create_dir_all(file.parent().unwrap())?;
        for (i, text) in ["ilk", "ikinci"].into_iter().enumerate() {
            fs::write(&file, text)?;
            assert_eq!(a.scan(b.id).await?["added"], 1);
            timeout(Duration::from_secs(10), async {
                while a.queue.snapshot()[i].status != jobs::Status::Done {
                    sleep(Duration::from_millis(30)).await;
                }
            })
            .await?;
            assert_eq!(a.scan(b.id).await?["added"], 0);
        }
        fs::remove_file(&file)?;
        a.scan(b.id).await?;
        assert_eq!(
            fs::read_to_string(
                a.home
                    .join("mirrors")
                    .join(b.id.to_string())
                    .join("1/file.txt")
            )?,
            "ilk"
        );
        assert!(suspicious(
            &(0..30).map(|i| (i.to_string(), String::new())).collect(),
            &BTreeMap::new()
        ));
        assert!(Automation::open(&a.home)?.report()[b.id.to_string()]["enabled"] == true);
        for n in [a, b] {
            n.endpoint().close().await;
            n.store.shutdown().await?;
        }
        Ok(())
    }
}

#[cfg(test)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn conflict_keeps_both() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let a = super::tests::device(tmp.path().join("a")).await?;
    let b = super::tests::device(tmp.path().join("b")).await?;
    for (x, y) in [(&a, &b), (&b, &a)] {
        x.remember(y.id)?;
        x.hint(y.id, y.address());
        x.command(
            json!({"op":"permission","kind":"mirror","peer":y.id.to_string(),"enabled":true}),
        )
        .await?;
        assert!(x.rule(y.id, &json!({"enabled":true,"merge":true})).is_err());
        x.rule(
            y.id,
            &json!({"enabled":true,"merge":true,"confirmMerge":true}),
        )?;
    }
    async fn pull(x: &Node, y: &Node) -> Result<()> {
        x.scan(y.id).await?;
        timeout(Duration::from_secs(8), async {
            while x
                .queue
                .snapshot()
                .iter()
                .any(|j| j.status != jobs::Status::Done)
            {
                sleep(Duration::from_millis(30)).await;
            }
        })
        .await?;
        Ok(())
    }
    let left = a.area("workspace")?;
    let right = b.area("workspace")?;
    left.write("file", "bir")?;
    pull(&b, &a).await?;
    assert_eq!(right.read_to_string("file")?, "bir");
    pull(&a, &b).await?;
    right.write("file", "ikinci")?;
    pull(&a, &b).await?;
    assert_eq!(left.read_to_string("file")?, "ikinci");
    left.write("file", "sol")?;
    right.write("file", "sağ")?;
    pull(&a, &b).await?;
    assert_eq!(left.read_to_string("file")?, "sol");
    let j = a.queue.snapshot().pop().unwrap();
    assert!(j.error.unwrap().contains("Çakışma"));
    a.command(json!({"op":"saveVersion","id":j.id,"dest":"other"}))
        .await?;
    assert_eq!(left.read_to_string("other")?, "sağ");
    for n in [a, b] {
        n.endpoint().close().await;
        n.store.shutdown().await?;
    }
    Ok(())
}

#[test]
fn temperature_gate() {
    let r = Rule {
        enabled: true,
        ..Default::default()
    };
    let mut p = Power {
        sampled: Some(Instant::now()),
        battery: Some(80),
        temperature: Some(400),
        ..Default::default()
    };
    assert!(!p.permits(&r));
    p.temperature = Some(399);
    assert!(p.permits(&r));
    p.thermal = Some(3);
    assert!(!p.permits(&r));
}
