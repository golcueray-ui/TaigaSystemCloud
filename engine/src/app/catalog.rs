//! Only a locally reviewed snapshot can leave this device. Remote reads consume it.
use super::*;

impl Node {
    pub(super) fn share_catalog(&self, id: EndpointId, msg: &Value) -> Result<Value> {
        let mut s = self.state.lock().unwrap();
        ensure!(
            !s.offline && s.visible && !s.session.support(id),
            "Paylaşım kapalı"
        );
        let a = s.access.get_mut(&id).context("Eş yok")?;
        a.catalog = None;
        if msg["cancel"] == true {
            return Ok(Value::Null);
        }
        ensure!(msg["confirm"] == true, "Yerel onay gerekli");
        let input = msg["rows"].as_array().context("Liste eksik")?;
        ensure!((1..=20).contains(&input.len()), "En çok 20 kayıt seçin");
        let mut list = vec![];
        for row in input {
            let name = field(row, "DisplayName")?;
            let version = field(row, "DisplayVersion")?;
            ensure!(
                !name.is_empty()
                    && name.len() <= 300
                    && version.len() <= 120
                    && !name.chars().chain(version.chars()).any(char::is_control),
                "Geçersiz kayıt"
            );
            list.push(json!({"DisplayName":name,"DisplayVersion":version}));
        }
        a.catalog = Some((Instant::now(), json!(list)));
        Ok(Value::Null)
    }
    pub(super) fn consume_catalog(&self, id: EndpointId) -> Result<Value> {
        let mut s = self.state.lock().unwrap();
        ensure!(
            s.visible && !s.offline && !s.session.support(id),
            "Uygulama listesi kapalı"
        );
        let (at, rows) = s
            .access
            .get_mut(&id)
            .and_then(|a| a.catalog.take())
            .context("Önce hedef cihazda listeyi paylaşın")?;
        ensure!(
            at.elapsed() < Duration::from_secs(90),
            "Liste izni sona erdi"
        );
        Ok(rows)
    }
}
#[cfg(test)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn one_time_catalog() -> Result<()> {
    let t = tempfile::tempdir()?;
    let a = super::tests::device(t.path().join("a")).await?;
    let b = super::tests::device(t.path().join("b")).await?;
    a.remember(b.id)?;
    b.remember(a.id)?;
    a.hint(b.id, b.address());
    let read = || a.command(json!({"op":"apps","peer":b.id.to_string()}));
    assert!(read().await.is_err());
    let mut msg = json!({"op":"shareApps","peer":a.id.to_string(),"rows":[{"DisplayName":"Örnek","DisplayVersion":"1","path":"private"}]});
    assert!(b.command(msg.clone()).await.is_err());
    msg["confirm"] = json!(true);
    b.command(msg.clone()).await?;
    assert_eq!(
        read().await?,
        json!([{"DisplayName":"Örnek","DisplayVersion":"1"}])
    );
    assert!(read().await.is_err());
    b.command(msg.clone()).await?;
    b.command(json!({"op":"visibility","visible":false}))
        .await?;
    assert!(b.command(json!({"op":"invite"})).await.is_err());
    b.command(json!({"op":"visibility","visible":true})).await?;
    assert!(read().await.is_err());
    b.command(msg.clone()).await?;
    msg["cancel"] = json!(true);
    b.command(msg).await?;
    assert!(read().await.is_err());
    for n in [a, b] {
        n.endpoint().close().await;
        n.store.shutdown().await?;
    }
    Ok(())
}

#[cfg(test)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn isolated_limits() -> Result<()> {
    let t = tempfile::tempdir()?;
    let node = super::tests::device(t.path().join("a")).await?;
    let a = iroh::SecretKey::generate().public();
    let b = iroh::SecretKey::generate().public();
    node.remember(a)?;
    node.remember(b)?;
    for _ in 0..5 {
        node.inbound_lease(a, "apps")?;
    }
    assert!(node.inbound_lease(a, "webOffer").is_err());
    node.inbound_lease(b, "webOffer")?;
    node.inbound_lease(a, "ping")?;
    node.inbound_lease(a, "range")?;
    node.endpoint().close().await;
    node.store.shutdown().await?;
    Ok(())
}

#[cfg(any(test, windows))]
const LIST_UPDATES: [&str; 5] = [
    "list",
    "--upgrade-available",
    "--source",
    "winget",
    "--disable-interactivity",
];

#[cfg(any(test, windows))]
fn update_report(bytes: &[u8]) -> Result<String> {
    ensure!(bytes.len() <= 128 * 1024, "WinGet listesi çok büyük");
    let report: String = std::str::from_utf8(bytes)?
        .chars()
        .filter(|c| {
            matches!(c, '\n' | '\t')
                || !(c.is_control()
                    || matches!(*c, '\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
        })
        .collect();
    ensure!(!report.trim().is_empty(), "WinGet sonucu yok");
    Ok(report)
}

#[cfg(windows)]
fn winget_path() -> Result<PathBuf> {
    use std::{ffi::OsString, os::windows::ffi::OsStringExt};
    use windows_sys::Win32::Storage::Packaging::Appx::{
        GetPackagePathByFullName, GetPackagesByPackageFamily,
    };
    // Resolve the registered App Installer family. Never search PATH, the working
    // directory, uninstaller strings, a user-supplied path or a peer's catalog.
    let family = windows_sys::w!("Microsoft.DesktopAppInstaller_8wekyb3d8bbwe");
    let mut names = [std::ptr::null_mut(); 16];
    let mut buffer = vec![0u16; 4096];
    let mut count = names.len() as u32;
    let mut len = buffer.len() as u32;
    // SAFETY: both writable lengths describe the corresponding live buffers.
    // Returned name pointers remain valid until buffer is dropped.
    let status = unsafe {
        GetPackagesByPackageFamily(
            family,
            &mut count,
            names.as_mut_ptr(),
            &mut len,
            buffer.as_mut_ptr(),
        )
    };
    ensure!(
        status == 0 && count == 1 && !names[0].is_null(),
        "Windows Uygulama Yükleyicisi bulunamadı veya tekil değil"
    );
    let mut path = vec![0u16; 32768];
    len = path.len() as u32;
    // SAFETY: name comes from the successful OS call above. len includes the terminator.
    let status = unsafe { GetPackagePathByFullName(names[0], &mut len, path.as_mut_ptr()) };
    ensure!(
        status == 0 && len > 1 && len as usize <= path.len(),
        "WinGet konumu alınamadı"
    );
    let bin = PathBuf::from(OsString::from_wide(&path[..len as usize - 1])).join("winget.exe");
    ensure!(bin.is_absolute() && bin.is_file(), "WinGet kullanılamıyor");
    Ok(bin)
}

#[cfg(windows)]
pub(super) fn check_apps() -> Result<String> {
    use std::{
        io::Read,
        os::windows::process::CommandExt,
        process::{Command, Stdio},
        thread,
    };
    use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;
    let bin = winget_path()?;
    let mut child = Command::new(&bin)
        .args(LIST_UPDATES)
        .current_dir(bin.parent().context("Paket yolu yok")?)
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()?;
    let started = Instant::now();
    let reader = child.stdout.take().context("Çıktı yok")?;
    let output = thread::spawn(move || {
        let mut bytes = vec![];
        reader.take(128 * 1024 + 1).read_to_end(&mut bytes)?;
        update_report(&bytes)
    });
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() < Duration::from_secs(45) => {
                thread::sleep(Duration::from_millis(150))
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                bail!("WinGet sorgusu durduruldu");
            }
        }
    };
    ensure!(
        status.success(),
        "WinGet sorgusu başarısız. Kaynak sözleşmelerini ve sürümü Windows üzerinde kontrol edin."
    );
    output
        .join()
        .map_err(|_| anyhow::anyhow!("Liste okunamadı"))?
}

#[cfg(test)]
#[test]
fn listing_only() -> Result<()> {
    assert_eq!(
        LIST_UPDATES,
        [
            "list",
            "--upgrade-available",
            "--source",
            "winget",
            "--disable-interactivity"
        ]
    );
    assert_eq!(update_report(b"A\r\nB\0")?, "A\nB");
    assert!(update_report(&vec![65; 128 * 1024 + 1]).is_err());
    assert!(update_report(&[0xff]).is_err());
    Ok(())
}
