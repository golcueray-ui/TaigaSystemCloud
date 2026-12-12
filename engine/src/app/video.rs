//! Single authorized viewer, one ordered QUIC stream. Never buffer an unbounded GOP.
use super::*;
use iroh::endpoint::SendStream;
use tokio::sync::broadcast;
#[cfg(any(test, windows, target_os = "android"))]
const MAX: usize = 2 * 1024 * 1024;
type Packet = Arc<Vec<u8>>;
pub(super) type Subscription = (
    Packet,
    broadcast::Receiver<Packet>,
    CancellationToken,
    Instant,
);
pub(super) struct Feed {
    config: Packet,
    frames: broadcast::Sender<Packet>,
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
            *slot = Some(Self {
                config: Arc::new(data),
                frames: broadcast::channel(4).0,
                congested: false,
            });
        } else {
            let feed = slot.as_mut().context("Önce video biçimi gerekli")?;
            // A full ring before enqueue means the single viewer will skip a frame.
            feed.congested |= feed.frames.len() >= 4;
            let _ = feed.frames.send(Arc::new(data));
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
    pub(super) fn subscribe(&self) -> Result<(Packet, broadcast::Receiver<Packet>)> {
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
    ) -> Result<()> {
        let stream_id = Arc::new(());
        let (config, mut frames, stop, until) = self.screen.subscribe(id, &stream_id)?;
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
                    Ok(packet) => {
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
            result=stream=>result
        }
    }

    #[cfg(any(test, windows, target_os = "android"))]
    pub(crate) async fn receive_video(
        &self,
        id: EndpointId,
        mut render: impl FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        let token = self.lease(id)?;
        let addr = self.state.lock().unwrap().hints.get(&id).map(|v| v.0);
        let task = async {
            let link = self.dial(id, addr, true).await?;
            let (mut tx, mut rx) = timeout(WAIT, link.open_bi()).await??;
            timeout(WAIT, tx.write_all(br#"{"op":"video1","tickets":true}"#)).await??;
            tx.finish()?;
            let mut first = true;
            loop {
                let mut length = [0; 4];
                timeout(Duration::from_secs(6), rx.read_exact(&mut length)).await??;
                let len = u32::from_be_bytes(length) as usize;
                ensure!((2..=MAX).contains(&len), "Kare sınırı");
                let mut data = vec![0; len];
                timeout(Duration::from_secs(2), rx.read_exact(&mut data)).await??;
                if data[0] == 3 {
                    ensure!(data.len() == 26 && data[1] <= 1, "Geçersiz giriş bileti");
                } else {
                    validate(&data)?;
                }
                ensure!(
                    (data[0] == 0) == first && !token.is_cancelled(),
                    "Beklenmeyen video biçimi"
                );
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
        b.receive_video(a.id, |_| panic!("no consent"))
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
        b.receive_video(a.id, |data| {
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
            dst.receive_video(src.id, |packet| {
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
            b.receive_video(a.id, |data| {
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
