//! Local measurements and bounded, consent-only device operations.
use super::*;
pub(super) struct Ring {
    pub id: EndpointId,
    pub answer: oneshot::Sender<bool>,
}
impl Node {
    pub(super) async fn ring(&self, id: EndpointId) -> Result<Value> {
        ensure!(
            cfg!(any(target_os = "android", test)),
            "Bu cihaz çaldırılamaz"
        );
        let (answer, result) = oneshot::channel();
        {
            let mut s = self.state.lock().unwrap();
            ensure!(
                s.visible && s.access.get(&id).is_some_and(|a| a.ring),
                "Çaldırma izni yok"
            );
            ensure!(
                s.last_ring
                    .is_none_or(|at| at.elapsed() >= Duration::from_secs(60)),
                "Bir dakika bekleyin"
            );
            s.last_ring = Some(Instant::now());
            s.ringing = Some(Ring { id, answer });
        }
        ensure!(
            timeout(Duration::from_secs(6), result).await??,
            "Ses başlatılamadı"
        );
        Ok(json!(true))
    }
    pub(super) fn ring_ack(&self, id: EndpointId, played: bool) -> Result<Value> {
        let mut s = self.state.lock().unwrap();
        ensure!(
            s.visible && s.access.get(&id).is_some_and(|a| a.ring),
            "İzin kapalı"
        );
        let ring = s
            .ringing
            .take_if(|r| r.id == id)
            .context("İstek sona erdi")?;
        let _ = ring.answer.send(played);
        Ok(Value::Null)
    }
    pub(super) fn metrics(&self) -> Value {
        #[cfg(windows)]
        let health = windows_health(true, true, true);
        #[cfg(not(windows))]
        let health = self.automation.health();
        json!({"os":std::env::consts::OS,"arch":std::env::consts::ARCH,"health":health,
            "threads":std::thread::available_parallelism().ok().map(|c|c.get()),
            "free":fs2::available_space(&self.home).ok(),"total":fs2::total_space(&self.home).ok()})
    }
}
#[cfg(any(windows, test))]
fn cpu_percent(previous: (u64, u64), now: (u64, u64)) -> Option<u64> {
    let idle = now.0.checked_sub(previous.0)?;
    let total = now.1.checked_sub(previous.1)?;
    total
        .checked_sub(idle)?
        .checked_mul(100)?
        .checked_div(total)
}

#[cfg(windows)]
pub(super) fn windows_health(cpu: bool, ram: bool, power: bool) -> Value {
    use windows_sys::Win32::{
        Foundation::FILETIME,
        System::{
            Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS},
            SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX},
            Threading::GetSystemTimes,
        },
    };
    static PREVIOUS: Mutex<Option<(u64, u64)>> = Mutex::new(None);
    let mut info = json!({});
    let mut memory = MEMORYSTATUSEX {
        dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    let mut battery = SYSTEM_POWER_STATUS::default();
    let (mut idle, mut kernel, mut user) = (
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
    );
    let ticks = |v: FILETIME| (u64::from(v.dwHighDateTime) << 32) | u64::from(v.dwLowDateTime);
    // All output buffers are stack owned and of the corresponding Win32 types.
    unsafe {
        if ram && GlobalMemoryStatusEx(&mut memory) != 0 {
            info["memory"] = json!(memory.ullTotalPhys);
            info["available"] = json!(memory.ullAvailPhys);
        }
        if power
            && GetSystemPowerStatus(&mut battery) != 0
            && battery.BatteryLifePercent <= 100
            && battery.BatteryFlag & 128 == 0
        {
            info["battery"] = json!(battery.BatteryLifePercent);
            info["charging"] = json!(battery.BatteryFlag & 8 != 0);
        }
        if cpu && GetSystemTimes(&mut idle, &mut kernel, &mut user) != 0 {
            let sample = (ticks(idle), ticks(kernel) + ticks(user));
            if let Some(old) = PREVIOUS.lock().unwrap().replace(sample) {
                info["cpu"] = json!(cpu_percent(old, sample));
            }
        }
    }
    info
}

#[cfg(test)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ring_requires_consent() -> Result<()> {
    assert_eq!(cpu_percent((5, 10), (15, 50)), Some(75));
    assert_eq!(cpu_percent((5, 10), (5, 10)), None);
    let t = tempfile::tempdir()?;
    let a = super::tests::device(t.path().join("a")).await?;
    let b = super::tests::device(t.path().join("b")).await?;
    a.remember(b.id)?;
    b.remember(a.id)?;
    a.hint(b.id, b.address());
    let send = || a.command(json!({"op":"ring","peer":b.id.to_string()}));
    assert!(send().await.is_err());
    b.command(json!({"op":"permission","kind":"ring","enabled":true,"peer":a.id.to_string()}))
        .await?;
    let answer = async {
        while b.command(json!({"op":"state"})).await?["ring"].is_null() {
            sleep(Duration::from_millis(20)).await;
        }
        b.ring_ack(a.id, true)
    };
    let (v, ack) = tokio::join!(send(), timeout(Duration::from_secs(5), answer));
    ack??;
    assert_eq!(v?, true);
    assert!(send().await.is_err());
    for n in [a, b] {
        n.endpoint().close().await;
        n.store.shutdown().await?;
    }
    Ok(())
}

fn magic_packet(mac: &str) -> Result<[u8; 102]> {
    let parts: Vec<_> = mac.split([':', '-']).collect();
    ensure!(parts.len() == 6, "Altı baytlık MAC adresi gerekli");
    let mut address = [0; 6];
    for (byte, part) in address.iter_mut().zip(parts) {
        ensure!(
            part.len() == 2 && part.bytes().all(|v| v.is_ascii_hexdigit()),
            "MAC adresi geçersiz"
        );
        *byte = u8::from_str_radix(part, 16)?;
    }
    ensure!(
        address[0] & 1 == 0 && address != [0; 6],
        "Tek cihaz adresi gerekli"
    );
    let mut packet = [255; 102];
    for copy in packet[6..].chunks_exact_mut(6) {
        copy.copy_from_slice(&address);
    }
    Ok(packet)
}
impl Node {
    // Local dispatcher only, no user-defined address, port or arbitrary payload.
    pub(super) fn wake_lan(&self, msg: &Value) -> Result<Value> {
        ensure!(msg["confirm"] == true, "Onay gerekli");
        let packet = magic_packet(field(msg, "mac")?)?;
        let ip = *self.address().ip();
        ensure!(ip.is_private(), "Yerel ağ gerekli");
        let sock = std::net::UdpSocket::bind((ip, 0))?;
        sock.set_broadcast(true)?;
        sock.set_nonblocking(true)?;
        let mut state = self.state.lock().unwrap();
        ensure!(!state.offline && state.visible, "Ağ veya uygulama kapalı");
        ensure!(
            state
                .last_wake
                .is_none_or(|t| t.elapsed() >= Duration::from_secs(10)),
            "Tekrar göndermeden önce bekleyin"
        );
        ensure!(
            sock.send_to(&packet, (std::net::Ipv4Addr::BROADCAST, 9))? == packet.len(),
            "Paket gönderilemedi"
        );
        state.last_wake = Some(Instant::now());
        Ok(Value::Null)
    }
}

#[test]
fn wake_packet_scope() -> Result<()> {
    let packet = magic_packet("02:ab:CD:00:11:22")?;
    assert_eq!(&packet[..6], &[255; 6]);
    assert!(
        packet[6..]
            .chunks_exact(6)
            .all(|v| v == [2, 171, 205, 0, 17, 34])
    );
    for mac in [
        "00:00:00:00:00:00",
        "ff:ff:ff:ff:ff:ff",
        "01-02-03-04-05-06",
        "00:11:22:33:44",
        "00:11:22:33:44:+1",
    ] {
        assert!(magic_packet(mac).is_err());
    }
    Ok(())
}
