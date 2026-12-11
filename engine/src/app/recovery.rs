//! Local-only Restic adapter. The remote request dispatcher cannot invoke it.
use super::*;
use chacha20poly1305::aead::{OsRng, rand_core::RngCore};
use std::{
    fs,
    io::Write,
    path::Path,
    process::{Command, Stdio},
};
use zeroize::Zeroizing;
const KEY: &str = "TaigaLabs-Recovery.key";

fn folder(s: &str) -> Result<PathBuf> {
    let p = fs::canonicalize(s)?;
    ensure!(p.is_dir(), "Klasör seçin");
    Ok(p)
}
fn apart(a: &Path, b: &Path) -> Result<()> {
    ensure!(
        !a.starts_with(b) && !b.starts_with(a),
        "Kaynak, anahtar, uygulama ve hedef klasörleri ayrı olmalı"
    );
    Ok(())
}
fn issue(dir: &Path) -> Result<()> {
    let mut random = Zeroizing::new([0; 32]);
    OsRng
        .try_fill_bytes(&mut *random)
        .map_err(|_| anyhow::anyhow!("Anahtar üretilemedi"))?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    let line = Zeroizing::new(data_encoding::BASE64URL_NOPAD.encode(&*random));
    writeln!(tmp, "{}", line.as_str())?;
    tmp.as_file().sync_all()?;
    tmp.persist_noclobber(dir.join(KEY))?;
    Ok(())
}

fn local_engine() -> Result<PathBuf> {
    let base = std::env::current_exe()?
        .parent()
        .context("Motor dizini")?
        .to_owned();
    let bin = base.join("engines").join(if cfg!(windows) {
        "restic.exe"
    } else {
        "restic"
    });
    ensure!(bin.is_file(), "Paket içinde Restic bulunamadı");
    Ok(bin)
}
pub(super) fn available() -> bool {
    local_engine().is_ok()
}
pub(super) fn suggested() -> Value {
    let Some(home) = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }) else {
        return json!([]);
    };
    let home = PathBuf::from(home);
    json!(
        [
            "Desktop",
            "Documents",
            "Downloads",
            "Pictures",
            "Music",
            "Videos"
        ]
        .iter()
        .map(|n| home.join(n))
        .filter(|p| p.is_dir())
        .collect::<Vec<_>>()
    )
}

struct Repository<'a> {
    bin: &'a Path,
    target: String,
    key: PathBuf,
}
impl Repository<'_> {
    fn run(&self, args: &[&str]) -> Result<Vec<u8>> {
        let mut child = Command::new(self.bin);
        for (key, _) in std::env::vars_os() {
            if key.to_string_lossy().to_uppercase().starts_with("RESTIC_") {
                child.env_remove(key);
            }
        }
        let out = child
            .arg("--repo")
            .arg(&self.target)
            .arg("--password-file")
            .arg(&self.key)
            .args(["--no-cache", "--json"])
            .args(args)
            .stdin(Stdio::null())
            .output()?;
        ensure!(
            out.status.success(),
            "Restic {} işlemi başarısız ({}). Kısmi sonuç kabul edilmedi.",
            args[0],
            out.status
        );
        Ok(out.stdout)
    }
}
#[cfg(unix)]
fn topology(a: &Path, b: &Path) -> Option<bool> {
    use std::os::unix::fs::MetadataExt;
    if a.metadata().ok()?.dev() == b.metadata().ok()?.dev() {
        Some(true)
    } else {
        None
    }
}
#[cfg(windows)]
fn topology(a: &Path, b: &Path) -> Option<bool> {
    // Never interpolate paths into a PowerShell command.
    let drive = |p: &Path| {
        let s = p.to_str()?.strip_prefix(r"\\?\")?;
        let c = s.chars().next()?;
        (c.is_ascii_alphabetic() && s.as_bytes().get(1) == Some(&b':')).then_some(c)
    };
    let a = drive(a)?;
    let b = drive(b)?;
    if a.eq_ignore_ascii_case(&b) {
        return Some(true);
    }
    let shell = PathBuf::from(std::env::var_os("SystemRoot")?)
        .join("System32/WindowsPowerShell/v1.0/powershell.exe");
    let out=Command::new(shell).env("TAIGA_A",a.to_string()).env("TAIGA_B",b.to_string())
        .args(["-NoProfile","-NonInteractive","-Command","$ErrorActionPreference='Stop'; (Get-Partition -DriveLetter $env:TAIGA_A).DiskNumber; (Get-Partition -DriveLetter $env:TAIGA_B).DiskNumber"]).output().ok()?;
    let text = String::from_utf8(out.stdout).ok()?;
    let ids = text
        .split_whitespace()
        .map(str::parse::<u32>)
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    (out.status.success() && ids.len() == 2).then(|| ids[0] == ids[1])
}
fn execute(bin: &Path, home: &Path, msg: &Value) -> Result<Value> {
    let action = field(msg, "action")?;
    let raw = field(msg, "repository")?;
    let local = if let Some(url) = raw.strip_prefix("rest:https://") {
        ensure!(
            !url.is_empty()
                && !url.contains(['@', '#', '?', '\\'])
                && !url.chars().any(char::is_whitespace),
            "REST adresi geçersiz"
        );
        None
    } else {
        Some(folder(raw)?)
    };
    let keys = folder(field(msg, "keys")?)?;
    apart(&keys, home)?;
    if let Some(dest) = &local {
        apart(&keys, dest)?;
        apart(dest, home)?;
    }
    let repo = Repository {
        bin,
        target: local
            .as_ref()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|| raw.into()),
        key: keys.join(KEY),
    };
    if action == "init" {
        if let Some(dest) = &local {
            ensure!(
                fs::read_dir(dest)?.next().is_none(),
                "Boş depo klasörü seçin"
            );
        }
        ensure!(
            msg["confirm"] == true,
            "Çevrimdışı anahtar hedefini onaylayın"
        );
        issue(&keys)?;
        repo.run(&["init", "--repository-version", "2"])?;
        let mut instructions = tempfile::NamedTempFile::new_in(&keys)?;
        writeln!(
            instructions,
            "TaigaSystemCloud · Developed by TaigaLabs\nRestic v2 · {}\nTaigaLabs-Recovery.key dosyasını çevrimdışı koruyun. Depo kaybolursa anahtar tek başına yetmez. Yeni sistemde anahtar klasöründen standart Restic ile erişin.\nrestic -r REPO -p TaigaLabs-Recovery.key snapshots\nrestic -r REPO -p TaigaLabs-Recovery.key check --read-data\nrestic -r REPO -p TaigaLabs-Recovery.key restore SNAPSHOT --target EMPTY_DIR --verify",
            repo.target
        )?;
        instructions.persist_noclobber(keys.join("TaigaLabs-Recovery.txt"))?;
        return Ok(json!({"initialized":true}));
    }
    ensure!(
        fs::symlink_metadata(&repo.key)?.is_file(),
        "Kurtarma anahtarı bulunamadı"
    );
    match action {
        "backup" => {
            let src = folder(field(msg, "source")?)?;
            apart(&src, home)?;
            apart(&src, &keys)?;
            if let Some(dest) = &local {
                apart(&src, dest)?;
            }
            let same = local.as_ref().and_then(|d| topology(&src, d));
            let output = repo.run(&[
                "backup",
                "--compression",
                "auto",
                "--exclude",
                KEY,
                "--exclude",
                "TaigaLabs-Recovery.txt",
                "--tag",
                "TaigaLabs",
                "--",
                src.to_str().context("Kaynak yolu")?,
            ])?;
            let summary = output
                .split(|b| *b == b'\n')
                .filter_map(|v| serde_json::from_slice::<Value>(v).ok())
                .find(|v| v["message_type"] == "summary")
                .context("Özet yok")?;
            let id = field(&summary, "snapshot_id")?;
            Ok(
                json!({"snapshot":id,"sameDisk":same,"files":summary["total_files_processed"],"bytes":summary["total_bytes_processed"],"verified":false}),
            )
        }
        "list" => Ok(serde_json::from_slice(&repo.run(&["snapshots"])?)?),
        "check" => {
            repo.run(&["check", "--read-data"])?;
            Ok(json!({"checked":true}))
        }
        "restore" => {
            let dest = folder(field(msg, "destination")?)?;
            apart(&dest, home)?;
            apart(&dest, &keys)?;
            if let Some(d) = &local {
                apart(&dest, d)?;
            }
            ensure!(
                fs::read_dir(&dest)?.next().is_none(),
                "Boş kurtarma klasörü gerekli"
            );
            let id = field(msg, "snapshot")?;
            ensure!(
                id.len() == 64 && id.bytes().all(|c| c.is_ascii_hexdigit()),
                "Tam anlık görüntü kimliği gerekli"
            );
            let mut args = vec![
                "restore",
                id,
                "--verify",
                "--target",
                dest.to_str().context("Hedef yolu")?,
            ];
            if let Some(path) = msg["include"].as_str() {
                ensure!(!path.is_empty(), "Seçim boş");
                args.extend(["--include", path]);
            }
            repo.run(&args)?;
            ensure!(
                fs::read_dir(&dest)?.next().is_some(),
                "Geri yüklenen veri yok"
            );
            Ok(json!({"restored":id,"verified":true}))
        }
        _ => bail!("Kurtarma işlemi desteklenmiyor"),
    }
}

impl Node {
    pub(super) async fn recovery(&self, msg: Value) -> Result<Value> {
        let _slot = self.backups.try_acquire().context("Yedekleme sürüyor")?;
        self.run_backup_command(msg).await
    }
    async fn run_backup_command(&self, msg: Value) -> Result<Value> {
        let home = self.home.clone();
        let mut planned = Schedule::default();
        if msg.get("hours").is_some() {
            planned.set(&msg)?;
        }
        let output = tokio::task::spawn_blocking(move || {
            let result = execute(&local_engine()?, &home, &msg)?;
            if msg["action"] == "backup" {
                jobs::save(
                    &home.join("last-backup.json"),
                    &json!({"time":jobs::now(),"result":result}),
                )?;
            }
            Ok::<_, anyhow::Error>(result)
        })
        .await??;
        if planned.next.is_some() {
            *self.schedule.lock().unwrap() = planned;
        }
        Ok(output)
    }
}

#[test]
#[ignore = "explicit verified local Restic fixture only"]
fn restore_real_file() -> Result<()> {
    let bin = PathBuf::from(std::env::var_os("TAIGA_RESTIC_TEST").context("Test motoru yok")?);
    let d = tempfile::tempdir()?;
    let path = |s: &str| d.path().join(s);
    for dir in ["repo", "key", "source", "out", "home"] {
        fs::create_dir(path(dir))?;
    }
    let mut req = json!({"action":"init","repository":path("repo"),"keys":path("key"),"source":path("source"),"destination":path("out"),"confirm":true});
    let run = |req: &Value| execute(&bin, &path("home"), req);
    run(&req)?;
    fs::write(path("source/a.txt"), "önce")?;
    req["action"] = json!("backup");
    let first = run(&req)?;
    assert_eq!(first["sameDisk"], true);
    fs::write(path("source/a.txt"), "sonra")?;
    run(&req)?;
    req["action"] = json!("check");
    run(&req)?;
    req["action"] = json!("list");
    assert_eq!(run(&req)?.as_array().unwrap().len(), 2);
    req["snapshot"] = first["snapshot"].clone();
    req["action"] = json!("restore");
    run(&req)?;
    assert_eq!(
        fs::read_to_string(path("out").join(path("source/a.txt").strip_prefix("/")?))?,
        "önce"
    );
    assert!(run(&req).is_err());
    Ok(())
}

// A schedule can only repeat an explicitly successful local action. Never save
// credentials, destinations or recovery material in a background command file.
#[derive(Default)]
pub(super) struct Schedule {
    next: Option<(Instant, Value)>,
    failed: bool,
}
impl Schedule {
    pub fn state(&self) -> Value {
        json!({"next":self.next.as_ref().map(|(at,_)|jobs::now()+at.saturating_duration_since(Instant::now()).as_secs()),"failed":self.failed})
    }
    fn set(&mut self, options: &Value) -> Result<()> {
        ensure!(
            options["action"] == "backup" && options["confirm"] == true,
            "Açık onay gerekli"
        );
        let hours = options["hours"].as_u64().context("Zaman aralığı eksik")?;
        ensure!(matches!(hours, 1 | 6 | 24), "Geçersiz yedekleme aralığı");
        let repeat = json!({"repository":field(options,"repository")?,"keys":field(options,"keys")?,
            "source":field(options,"source")?,"action":"backup","hours":hours,"confirm":true});
        self.failed = false;
        self.next = Some((Instant::now() + Duration::from_secs(hours * 3600), repeat));
        Ok(())
    }
    fn take_due(&mut self, now: Instant) -> Option<Value> {
        if self.next.as_ref().is_some_and(|(at, _)| *at <= now) {
            self.next.take().map(|(_, v)| v)
        } else {
            None
        }
    }
}
impl Node {
    pub(super) async fn run_schedule(self: Arc<Self>) {
        loop {
            sleep(Duration::from_secs(30)).await;
            let Ok(_slot) = self.backups.try_acquire() else {
                continue;
            };
            let msg = self.schedule.lock().unwrap().take_due(Instant::now());
            if let Some(msg) = msg
                && self.run_backup_command(msg).await.is_err()
            {
                self.schedule.lock().unwrap().failed = true;
            }
        }
    }
}
#[test]
fn backup_timer() -> Result<()> {
    let mut s = Schedule::default();
    let mut v = json!({"action":"restore","hours":1,"confirm":true,"source":"A","repository":"B","keys":"C","other":"unused"});
    assert!(s.set(&v).is_err());
    v["action"] = json!("backup");
    s.set(&v)?;
    assert!(s.take_due(Instant::now()).is_none());
    let later = Instant::now() + Duration::from_secs(3601);
    assert!(s.take_due(later).unwrap().get("other").is_none());
    assert!(s.take_due(later).is_none());
    Ok(())
}
