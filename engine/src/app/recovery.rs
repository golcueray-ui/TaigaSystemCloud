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
fn planned_bytes(output: &[u8]) -> Result<u64> {
    for line in output
        .split(|b| *b == b'\n')
        .rev()
        .filter(|line| !line.is_empty())
    {
        let row: Value = serde_json::from_slice(line)?;
        if row["message_type"] == "summary" {
            return row["total_bytes"].as_u64().context("Kurtarma boyutu yok");
        }
    }
    bail!("Kurtarma ön kontrolü eksik")
}

fn check_space(bytes: u64, free: u64) -> Result<()> {
    ensure!(
        free > 0 && bytes <= free,
        "Kurtarma için yetersiz alan. Gerekli en az {bytes} bayt, boş {free} bayt"
    );
    Ok(())
}

#[test]
fn restore_space() {
    assert!(planned_bytes(br#"{"message_type":"summary"}"#).is_err());
    assert!(planned_bytes(br#"{"message_type":"status","total_bytes":4}"#).is_err());
    assert!(check_space(10, 9).is_err());
    assert!(check_space(0, 0).is_err());
    assert!(check_space(10, 11).is_ok());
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
fn snapshot(msg: &Value) -> Result<&str> {
    let id = field(msg, "snapshot")?;
    ensure!(
        id.len() == 64 && id.bytes().all(|c| c.is_ascii_hexdigit()),
        "Tam anlık görüntü kimliği gerekli"
    );
    Ok(id)
}

fn node_path(s: &str) -> Result<()> {
    ensure!(
        s.starts_with('/')
            && s.len() <= 4096
            && !s.contains(['\\', '*', '?', '[', ']'])
            && !s.chars().any(char::is_control),
        "Bu yol güvenle seçilemiyor"
    );
    if s != "/" {
        for part in s[1..].split('/') {
            ensure!(!matches!(part, "" | "." | ".."), "Geçersiz yedek yolu");
        }
    }
    Ok(())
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
        "browse" => {
            let id = snapshot(msg)?;
            let folder = field(msg, "folder")?;
            node_path(folder)?;
            let output = repo.run(&["ls", id, folder])?;
            let mut rows = vec![];
            for line in output.split(|b| *b == b'\n').filter(|b| !b.is_empty()) {
                let row: Value = serde_json::from_slice(line)?;
                let Some(path) = row["path"].as_str() else {
                    continue;
                };
                if path == folder || !matches!(row["type"].as_str(), Some("dir" | "file")) {
                    continue;
                }
                let parent = path
                    .rsplit_once('/')
                    .map(|(d, _)| if d.is_empty() { "/" } else { d });
                if parent != Some(folder) {
                    continue;
                }
                rows.push(json!({"path":path,"folder":row["type"]=="dir","bytes":row["size"]}));
            }
            Ok(json!(rows))
        }
        "inspect" | "backup" => {
            let src = fs::canonicalize(field(msg, "source")?)?;
            let meta = fs::metadata(&src)?;
            ensure!(meta.is_dir() || meta.is_file(), "Dosya veya klasör seçin");
            if meta.is_file() {
                let name = src
                    .file_name()
                    .and_then(|n| n.to_str())
                    .context("Dosya adı")?;
                ensure!(
                    !name.eq_ignore_ascii_case(KEY)
                        && !name.eq_ignore_ascii_case("TaigaLabs-Recovery.txt"),
                    "Kurtarma bilgilerini ayrı saklayın"
                );
            }
            apart(&src, home)?;
            apart(&src, &keys)?;
            if let Some(dest) = &local {
                apart(&src, dest)?;
            }
            let same = local.as_ref().and_then(|d| topology(&src, d));
            let free = local.as_ref().map(fs2::available_space).transpose()?;
            if action == "inspect" {
                return Ok(json!({"sameDisk":same,"sameKeyDisk":topology(&src,&keys),
                "free":free,"fileBytes":meta.is_file().then_some(meta.len())}));
            }
            ensure!(free != Some(0), "Yedek deposunda boş alan yok");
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
            let id = snapshot(msg)?;
            let mut args = vec![
                "restore",
                id,
                "--verify",
                "--target",
                dest.to_str().context("Hedef yolu")?,
            ];
            if let Some(path) = msg["include"].as_str() {
                node_path(path)?;
                args.extend(["--include", path]);
            }
            let mut plan = args.clone();
            plan[2] = "--dry-run";
            let output = repo.run(&plan)?;
            let bytes = planned_bytes(&output)?;
            check_space(bytes, fs2::available_space(&dest)?)?;
            ensure!(
                fs::read_dir(&dest)?.next().is_none(),
                "Hedef ön kontrolden sonra değişti"
            );
            repo.run(&args)?;
            if let Some(path) = msg["include"].as_str() {
                let mut current = dest.clone();
                for part in path.split('/').skip(1) {
                    files::filename(part)?;
                    current.push(part);
                    let m = fs::symlink_metadata(&current)?;
                    ensure!(!m.is_symlink(), "Bağlantı hedefi kabul edilmedi");
                }
            }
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
    fs::write(path("source/other.txt"), "kapsam dışı")?;
    req["action"] = json!("inspect");
    assert_eq!(run(&req)?["sameKeyDisk"], true);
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
    // A clean installation has no old device database, keys or source tree.
    fs::create_dir(path("new-install"))?;
    fs::create_dir(path("single"))?;
    fs::create_dir(path("offline"))?;
    fs::copy(path("key").join(KEY), path("offline").join(KEY))?;
    fs::rename(path("source"), path("unmounted"))?;
    let clean = |request: &Value| execute(&bin, &path("new-install"), request);
    let mut later = json!({"repository":path("repo"),"keys":path("offline"),"action":"list"});
    let versions = clean(&later)?;
    assert!(
        versions
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v["id"] == first["snapshot"])
    );
    later["snapshot"] = first["snapshot"].clone();
    later["action"] = json!("browse");
    later["folder"] = json!(path("source"));
    let rows = clean(&later)?;
    assert_eq!(rows.as_array().unwrap().len(), 2);
    later["action"] = json!("restore");
    later["destination"] = json!(path("single"));
    later["include"] = json!("/**");
    assert!(clean(&later).is_err());
    later["include"] = json!(path("source/a.txt"));
    clean(&later)?;
    let restored = path("single").join(path("source").strip_prefix("/")?);
    assert_eq!(fs::read_to_string(restored.join("a.txt"))?, "önce");
    assert!(!restored.join("other.txt").exists());
    later["source"] = json!(restored.join("a.txt"));
    later["action"] = json!("inspect");
    assert_eq!(clean(&later)?["fileBytes"], "önce".len());
    later["action"] = json!("backup");
    assert_eq!(clean(&later)?["files"], 1);
    later["source"] = json!(path("offline").join(KEY));
    assert!(clean(&later).is_err());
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
// Registry inventory only. Do not evaluate uninstall strings, open URLs, or use
// Win32_Product, which may trigger package repair.
#[cfg(windows)]
pub(super) fn inventory(home: &Path, msg: &Value) -> Result<Value> {
    ensure!(msg["confirm"] == true, "Yerel onay gerekli");
    let dst = folder(field(msg, "directory")?)?;
    apart(&dst, home)?;
    let shell = PathBuf::from(std::env::var_os("SystemRoot").context("Windows dizini yok")?)
        .join("System32/WindowsPowerShell/v1.0/powershell.exe");
    let script = r#"
[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false)
$roots = @('HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*',
           'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*',
           'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*')
$apps = @(Get-ItemProperty -Path $roots -ErrorAction SilentlyContinue |
  Where-Object { $_.DisplayName -and !$_.SystemComponent } |
  Select-Object DisplayName, DisplayVersion, Publisher |
  Sort-Object DisplayName, DisplayVersion, Publisher -Unique)
ConvertTo-Json -InputObject $apps -Compress
"#;
    let output = Command::new(shell)
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .stdin(Stdio::null())
        .output()?;
    ensure!(output.status.success(), "Program listesi okunamadı");
    let programs: Vec<Value> = serde_json::from_slice(&output.stdout)?;
    ensure!(!programs.is_empty(), "Kayıt bulunamadı");
    let mut tmp = tempfile::NamedTempFile::new_in(&dst)?;
    serde_json::to_writer_pretty(
        &mut tmp,
        &json!({"format":1,"time":jobs::now(),"programs":programs}),
    )?;
    tmp.as_file().sync_all()?;
    let file = dst.join(format!("TaigaLabs-Programs-{}.json", jobs::now()));
    tmp.persist_noclobber(&file)?;
    Ok(json!({"count":programs.len(),"file":file}))
}
