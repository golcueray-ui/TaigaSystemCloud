//! Single authorized viewer, one ordered QUIC stream. Never buffer an unbounded GOP.
use super::*;
use iroh::endpoint::SendStream;
use tokio::sync::broadcast;
#[cfg(any(test, windows, target_os = "android"))]
const MAX: usize = 2 * 1024 * 1024;
// 10 ms mono signed 16-bit little endian. Keep below minimum QUIC MTU.
pub(super) const SAMPLES: usize = 960;
async fn sound_datagrams(
    link: Option<&Connection>,
    mut audio: tokio::sync::mpsc::Receiver<Vec<u8>>,
) {
    if let Some(conn) = link {
        let mut seq = 0u32;
        while let Some(pcm) = audio.recv().await {
            let mut out = Vec::with_capacity(SAMPLES + 5);
            out.push(4);
            out.extend_from_slice(&seq.to_be_bytes());
            out.extend_from_slice(&pcm);
            if conn.send_datagram(out.into()).is_err() {
                break;
            }
            seq = seq.wrapping_add(1);
        }
    }
    drop(audio);
    std::future::pending::<()>().await
}
type Packet = Arc<Vec<u8>>;
type AccessUnit = (Packet, Packet);
pub(super) type Subscription = (
    Packet,
    broadcast::Receiver<AccessUnit>,
    CancellationToken,
    Instant,
);
pub(super) struct Feed {
    config: Packet,
    frames: broadcast::Sender<AccessUnit>,
    #[cfg(any(test, windows, target_os = "android"))]
    congested: bool,
}
#[cfg(any(test, windows, target_os = "android"))]
fn validate(data: &[u8]) -> Result<()> {
    ensure!((2..=MAX).contains(&data.len()), "Video paket boyutu");
    match data[0] {
        0 => {
            ensure!(
                (12..=65536).contains(&data.len()) && matches!(data[1], 1 | 2),
                "Kodek başlığı"
            );
            let w = u16::from_be_bytes(data[2..4].try_into()?);
            let h = u16::from_be_bytes(data[4..6].try_into()?);
            let csd = u32::from_be_bytes(data[6..10].try_into()?) as usize;
            ensure!(
                w.min(h) >= 16
                    && w.max(h) <= 2560
                    && w.min(h) <= 1440
                    && (1..=data.len() - 10).contains(&csd),
                "Görüntü sınırı"
            );
        }
        1 | 2 => {}
        _ => bail!("Video paket türü"),
    }
    Ok(())
}
impl Feed {
    #[cfg(any(test, windows, target_os = "android"))]
    pub(super) fn push(slot: &mut Option<Self>, data: Vec<u8>) -> Result<()> {
        validate(&data)?;
        if data[0] == 0 {
            if let Some(feed) = slot {
                ensure!(data[1] == feed.config[1], "Oturum içinde kodek değişemez");
                feed.config = Arc::new(data);
                return Ok(());
            }
            *slot = Some(Self {
                config: Arc::new(data),
                frames: broadcast::channel(4).0,
                congested: false,
            });
        } else {
            let feed = slot.as_mut().context("Önce video biçimi gerekli")?;
            // A full ring before enqueue means the single viewer will skip a frame.
            feed.congested |= feed.frames.len() >= 4;
            let _ = feed.frames.send((feed.config.clone(), Arc::new(data)));
        }
        Ok(())
    }
    // Sampled by the projection watchdog only, never a remote rate command.
    #[cfg(any(test, windows, target_os = "android"))]
    pub(super) fn feedback(&mut self) -> i32 {
        let overrun = std::mem::take(&mut self.congested);
        if self.frames.receiver_count() == 0 {
            0
        } else if overrun {
            2
        } else {
            1
        }
    }
    pub(super) fn subscribe(&self) -> Result<(Packet, broadcast::Receiver<AccessUnit>)> {
        ensure!(self.frames.receiver_count() == 0, "İzleyici bağlı");
        Ok((self.config.clone(), self.frames.subscribe()))
    }
}

async fn send(tx: &mut SendStream, data: &[u8]) -> Result<()> {
    tx.write_all(&(data.len() as u32).to_be_bytes()).await?;
    tx.write_all(data).await?;
    Ok(())
}
impl Node {
    pub(super) async fn send_video(
        &self,
        id: EndpointId,
        mut tx: SendStream,
        tickets: bool,
        link: Option<&Connection>,
    ) -> Result<()> {
        let stream_id = Arc::new(());
        let (audio_tx, audio_rx) = tokio::sync::mpsc::channel(4);
        let offer = link
            .and_then(|c| c.max_datagram_size())
            .filter(|m| *m >= SAMPLES + 5)
            .map(|_| audio_tx);
        let (mut config, mut frames, stop, until) = self.screen.subscribe(id, &stream_id, offer)?;
        let mut key = false;
        let stream = async {
            timeout(WAIT, send(&mut tx, &config)).await??;
            loop {
                let next = tokio::select! {
                    _=tx.stopped()=>return Ok(()),
                    next=frames.recv()=>next
                };
                match next {
                    Err(broadcast::error::RecvError::Lagged(_)) => {
                        key = false;
                        continue;
                    }
                    Err(_) => return Ok(()),
                    Ok((format, packet)) => {
                        // Carry configuration alongside every queued unit. After a
                        // lag or a resize, no dependent frame can precede its IDR.
                        if !Arc::ptr_eq(&config, &format) {
                            if packet[0] != 1 {
                                continue;
                            }
                            timeout(WAIT, send(&mut tx, &format)).await??;
                            config = format;
                        }
                        if packet[0] == 1 {
                            key = true;
                        }
                        if key {
                            timeout(Duration::from_secs(2), send(&mut tx, &packet)).await??;
                            if tickets && let Some(permit) = self.video_ticket(id, &stream_id)? {
                                timeout(Duration::from_secs(1), send(&mut tx, &permit)).await??;
                            }
                        }
                    }
                }
            }
        };
        tokio::select! {biased;
            _=stop.cancelled()=>bail!("Paylaşım sona erdi"),
            _=sleep(until.saturating_duration_since(Instant::now()))=>bail!("Oturum süresi doldu"),
            result=stream=>result,
            _=sound_datagrams(link,audio_rx)=>unreachable!(),
        }
    }

    #[cfg(any(test, windows, target_os = "android"))]
    pub(crate) async fn receive_video(
        &self,
        id: EndpointId,
        audio: bool,
        mut render: impl FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        let token = self.lease(id)?;
        let addr = self.state.lock().unwrap().hints.get(&id).map(|v| v.0);
        let task = async {
            let link = self.dial(id, addr, true).await?;
            let (mut tx, mut rx) = timeout(WAIT, link.open_bi()).await??;
            let request = if audio {
                r#"{"op":"video1","tickets":true,"audio":"pcm48-v1"}"#
            } else {
                r#"{"op":"video1","tickets":true}"#
            };
            timeout(WAIT, tx.write_all(request.as_bytes())).await??;
            tx.finish()?;
            let mut first = true;
            let mut video_codec = None;
            let mut need_key = true;
            let mut last_config = None::<Instant>;
            let mut last = None;
            let mut window = Instant::now();
            let mut packets = 0;
            let mut queue = std::collections::VecDeque::<Vec<u8>>::with_capacity(10);
            let mut policy = playback::PlaybackPolicy::new(1, 48000, 20, 60, Default::default());
            let mut tick = tokio::time::interval(Duration::from_millis(10));
            tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            let mut playing = false;
            let mut fresh = Instant::now();
            loop {
                let frame = async {
                    let mut length = [0; 4];
                    timeout(Duration::from_secs(6), rx.read_exact(&mut length)).await??;
                    let len = u32::from_be_bytes(length) as usize;
                    ensure!((2..=MAX).contains(&len), "Kare sınırı");
                    let mut data = vec![0; len];
                    timeout(Duration::from_secs(2), rx.read_exact(&mut data)).await??;
                    Ok::<_, anyhow::Error>(data)
                };
                // Do not cancel a partial read when a datagram arrives.
                tokio::pin!(frame);
                let data = loop {
                    tokio::select! {
                        result=&mut frame=>break result?,
                        _=tick.tick(),if playing=>{
                            if fresh.elapsed()>Duration::from_millis(100){queue.clear();playing=false;}
                            let plan=policy.plan(queue.len()*480,480);
                            queue.drain(..plan.skip/480);
                            if plan.copy>0 && let Some(p)=queue.pop_front(){
                                ensure!(!token.is_cancelled(),"İzin kaldırıldı");
                                render(&p)?;
                            }
                        }
                        next=link.read_datagram(),if audio && !first=>{
                            let packet=next?;
                            ensure!(packet.len()==SAMPLES+5 && packet[0]==4,"Ses paketi geçersiz");
                            if window.elapsed()>=Duration::from_secs(1){window=Instant::now();packets=0;}
                            packets+=1;
                            ensure!(packets<=200,"Ses paket sınırı");
                            let seq=u32::from_be_bytes(packet[1..5].try_into()?);
                            if last.is_none_or(|prev|seq>prev) {
                                last=Some(seq);
                                fresh=Instant::now();
                                if !playing { tick.reset();playing=true; }
                                if queue.len()==10 {queue.pop_front();}
                                queue.push_back(packet.to_vec());
                            }
                        }
                    }
                };
                if data[0] == 3 {
                    ensure!(data.len() == 26 && data[1] <= 1, "Geçersiz giriş bileti");
                } else {
                    validate(&data)?;
                }
                ensure!(!token.is_cancelled(), "İzin kaldırıldı");
                if data[0] == 0 {
                    ensure!(
                        video_codec.get_or_insert(data[1]) == &data[1],
                        "Kodek değişti"
                    );
                    ensure!(
                        last_config.is_none_or(|t| t.elapsed() >= Duration::from_secs(1)),
                        "Sık video biçimi değişikliği"
                    );
                    last_config = Some(Instant::now());
                    need_key = true;
                } else {
                    ensure!(!first && (!need_key || data[0] == 1), "Ana kare bekleniyor");
                    need_key = false;
                }
                first = false;
                self.seen(id, &link);
                render(&data)?;
            }
        };
        tokio::select! {biased;
            _=token.cancelled()=>bail!("İzin kaldırıldı"),
            result=timeout(Duration::from_secs(300),task)=>result?
        }
    }
}

#[cfg(test)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn video_scope() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let a = super::tests::device(tmp.path().join("a")).await?;
    let b = super::tests::device(tmp.path().join("b")).await?;
    a.remember(b.id)?;
    b.remember(a.id)?;
    b.hint(a.id, a.address());
    assert!(
        b.receive_video(a.id, false, |_| panic!("no consent"))
            .await
            .is_err()
    );
    a.start_screen(b.id)?;
    assert!(a.video_packet(vec![0; 10]).is_err());
    assert!(a.video_packet(vec![1; MAX + 1]).is_err());
    a.video_packet(vec![0, 1, 5, 0, 2, 208, 0, 0, 0, 2, 1, 2])?;
    let mut received = Vec::new();
    let result = timeout(
        Duration::from_secs(5),
        b.receive_video(a.id, false, |data| {
            received.push(data[0]);
            if data[0] == 0 {
                a.video_packet(vec![2, 1])?;
                a.video_packet(vec![1, 2])?;
                a.video_packet(vec![2, 3])?;
            } else if data[0] == 2 {
                a.stop_screen();
            }
            Ok(())
        }),
    )
    .await?;
    assert!(result.is_err());
    assert_eq!(received, [0, 1, 2]);
    assert!(a.video_packet(vec![1, 1]).is_err());
    for n in [a, b] {
        n.endpoint().close().await;
        n.store.shutdown().await?;
    }
    Ok(())
}

#[cfg(test)]
#[test]
fn bounded_video_feedback() -> Result<()> {
    let mut feed = None;
    Feed::push(&mut feed, vec![0, 1, 5, 0, 2, 208, 0, 0, 0, 2, 1, 2])?;
    assert_eq!(feed.as_mut().unwrap().feedback(), 0);
    let (_, mut viewer) = feed.as_ref().unwrap().subscribe()?;
    assert!(feed.as_ref().unwrap().subscribe().is_err());
    assert_eq!(feed.as_mut().unwrap().feedback(), 1);
    for _ in 0..5 {
        Feed::push(&mut feed, vec![2, 1])?;
    }
    assert!(matches!(
        viewer.try_recv(),
        Err(broadcast::error::TryRecvError::Lagged(1))
    ));
    assert_eq!(feed.as_mut().unwrap().feedback(), 2);
    assert_eq!(feed.as_mut().unwrap().feedback(), 1);
    drop(viewer);
    assert_eq!(feed.as_mut().unwrap().feedback(), 0);
    Ok(())
}

#[cfg(test)]
#[ignore = "scripts/test-codec.py supplies real local FFmpeg samples"]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn codec_over_iroh() -> Result<()> {
    use std::{fs, io::Write};
    let dir = PathBuf::from(std::env::var_os("TAIGA_TEST_VIDEO").context("sample dir")?);
    let tmp = tempfile::tempdir()?;
    let a = super::tests::device(tmp.path().join("a")).await?;
    let b = super::tests::device(tmp.path().join("b")).await?;
    for (src, dst, codec) in [(&a, &b, "avc"), (&b, &a, "hevc")] {
        src.remember(dst.id)?;
        dst.remember(src.id)?;
        dst.hint(src.id, src.address());
        let data = fs::read(dir.join(codec))?;
        let mut bytes = data.as_slice();
        let mut packets = vec![];
        while !bytes.is_empty() {
            let len = u32::from_be_bytes(bytes[..4].try_into()?) as usize;
            packets.push(&bytes[4..4 + len]);
            bytes = &bytes[4 + len..];
        }
        assert_eq!(packets.len(), 9);
        src.start_screen(dst.id)?;
        src.video_packet(packets[0].to_vec())?;
        let mut out = vec![];
        let mut index = 0;
        let _ = timeout(
            WAIT,
            dst.receive_video(src.id, false, |packet| {
                assert_eq!(packet, packets[index]);
                out.write_all(&(packet.len() as u32).to_be_bytes())?;
                out.write_all(packet)?;
                index += 1;
                if index == packets.len() {
                    src.stop_screen();
                } else {
                    src.video_packet(packets[index].to_vec())?;
                }
                Ok(())
            }),
        )
        .await?;
        assert_eq!(index, 9);
        assert_eq!(out, data);
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(dir.join(format!("{codec}.received")))?
            .write_all(&out)?;
    }
    for n in [a, b] {
        n.endpoint().close().await;
        n.store.shutdown().await?;
    }
    Ok(())
}

#[cfg(test)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn video_input_scope() -> Result<()> {
    let t = tempfile::tempdir()?;
    let a = super::tests::device(t.path().join("a")).await?;
    let b = super::tests::device(t.path().join("b")).await?;
    a.remember(b.id)?;
    b.remember(a.id)?;
    b.hint(a.id, a.address());
    a.start_screen(b.id)?;
    a.allow_pointer(b.id, true)?;
    a.video_packet(vec![0, 1, 5, 0, 2, 208, 0, 0, 0, 2, 1, 2])?;
    let (sender, mut permits) = tokio::sync::mpsc::channel(2);
    let viewer = tokio::spawn({
        let a = a.clone();
        let b = b.clone();
        async move {
            b.receive_video(a.id, false, |data| {
                if data[0] == 0 {
                    a.video_packet(vec![1, 2])?;
                }
                if data[0] == 3 {
                    assert_eq!(data[1], 1);
                    sender.try_send(data_encoding::HEXLOWER.encode(&data[2..]))?;
                }
                Ok(())
            })
            .await
        }
    });
    let ticket = timeout(WAIT, permits.recv()).await?.context("Bilet yok")?;
    let mut action =
        json!({"op":"input","peer":a.id.to_string(),"kind":"text","ticket":ticket,"text":"İğüş Ç"});
    b.command(action.clone()).await?;
    assert_eq!(a.take_input().unwrap()["text"], "İğüş Ç");
    assert!(b.command(action.clone()).await.is_err());
    a.video_packet(vec![2, 3])?;
    action["ticket"] = json!(timeout(WAIT, permits.recv()).await?.context("Bilet yok")?);
    viewer.abort();
    let _ = viewer.await;
    timeout(WAIT, async {
        while a.video_feedback() != 0 {
            sleep(Duration::from_millis(15)).await;
        }
    })
    .await?;
    assert!(b.command(action).await.is_err());
    assert!(a.take_input().is_none());
    a.stop_screen();
    for n in [a, b] {
        n.endpoint().close().await;
        n.store.shutdown().await?;
    }
    Ok(())
}

#[cfg(test)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn system_sound_scope() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let a = super::tests::device(tmp.path().join("a")).await?;
    let b = super::tests::device(tmp.path().join("b")).await?;
    a.remember(b.id)?;
    b.remember(a.id)?;
    b.hint(a.id, a.address());
    let mut old = 0;
    for (grant, listen) in [(false, true), (true, false), (true, true)] {
        a.start_screen(b.id)?;
        let serial = if grant { a.allow_audio(b.id)? } else { 0 };
        assert!(!a.system_audio(serial, &[]));
        a.video_packet(vec![0, 1, 5, 0, 2, 208, 0, 0, 0, 2, 1, 2])?;
        let mut got = false;
        let result = timeout(
            Duration::from_secs(5),
            b.receive_video(a.id, listen, |p| {
                if p[0] == 0 {
                    assert!(!a.system_audio(old, &[17; SAMPLES]));
                    assert!(!a.system_audio(serial, &[17; SAMPLES - 1]));
                    assert_eq!(a.system_audio(serial, &[17; SAMPLES]), grant && listen);
                    if grant && listen {
                        assert!(a.system_audio(serial, &[17; SAMPLES]));
                    }
                    if !grant || !listen {
                        a.stop_screen();
                    }
                } else {
                    assert_eq!(p[0], 4);
                    assert_eq!(p[5..], [17; SAMPLES]);
                    got = true;
                    a.stop_screen();
                }
                Ok(())
            }),
        )
        .await?;
        assert!(result.is_err());
        assert_eq!(got, grant && listen);
        assert!(!a.system_audio(serial, &[]));
        old = serial;
    }
    for node in [a, b] {
        node.endpoint().close().await;
        node.store.shutdown().await?;
    }
    Ok(())
}

#[cfg(test)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn resolution_switch() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let host = super::tests::device(dir.path().join("host")).await?;
    let client = super::tests::device(dir.path().join("client")).await?;
    host.remember(client.id)?;
    client.remember(host.id)?;
    client.hint(host.id, host.address());
    host.start_screen(client.id)?;
    let header = vec![0, 1, 5, 0, 2, 208, 0, 0, 0, 2, 1, 2];
    host.video_packet(header.clone())?;
    let mut next = header.clone();
    next[2] = 4;
    let send = async {
        sleep(Duration::from_millis(1200)).await;
        host.video_packet(next.clone())?;
        host.video_packet(vec![2, 20])?;
        host.video_packet(vec![1, 30])
    };
    let mut got = Vec::new();
    let view = client.receive_video(host.id, false, |p| {
        got.push(p.to_vec());
        if got.len() == 1 {
            host.video_packet(vec![1, 10])?;
        }
        if got.len() == 4 {
            host.stop_screen();
        }
        Ok(())
    });
    let (outcome, sent) =
        timeout(Duration::from_secs(5), async { tokio::join!(view, send) }).await?;
    sent?;
    assert!(outcome.is_err());
    assert_eq!(got, [header, vec![1, 10], next, vec![1, 30]]);
    for n in [host, client] {
        n.endpoint().close().await;
        n.store.shutdown().await?;
    }
    Ok(())
}
