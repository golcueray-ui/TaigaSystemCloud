//! Consent-scoped, ephemeral screen sessions. The OS capture adapter is the only producer.
use super::*;
#[derive(Default)]
pub(super) struct Screen(Mutex<Option<Cast>>);
struct Cast {
    id: EndpointId,
    stop: CancellationToken,
    until: Instant,
    pointer: bool,
    keyboard: bool,
    ticket: Option<(Instant, String)>,
    pending: Option<(Instant, Value)>,
    video: Option<video::Feed>,
    sound: Option<u64>,
    audio: Option<tokio::sync::mpsc::Sender<Vec<u8>>>,
    stream: std::sync::Weak<()>,
    frame: Option<(Instant, Vec<u8>)>,
}
impl Cast {
    fn live(&self) -> bool {
        !self.stop.is_cancelled() && Instant::now() < self.until
    }
}
impl Screen {
    pub(super) fn subscribe(
        &self,
        id: EndpointId,
        stream: &Arc<()>,
        audio: Option<tokio::sync::mpsc::Sender<Vec<u8>>>,
    ) -> Result<video::Subscription> {
        let mut lock = self.0.lock().unwrap();
        let c = lock
            .as_mut()
            .filter(|c| c.id == id && c.live())
            .context("İzleme izni yok")?;
        let (header, rx) = c.video.as_ref().context("Video kapalı")?.subscribe()?;
        c.ticket = None;
        c.pending = None;
        c.stream = Arc::downgrade(stream);
        c.audio = audio.filter(|_| c.sound.is_some());
        Ok((header, rx, c.stop.clone(), c.until))
    }
}
impl Node {
    // A ticket can only travel on the live, locally approved video stream.
    fn current_stream(c: &Cast) -> bool {
        c.video.is_none() || c.stream.upgrade().is_some()
    }
    pub(super) fn video_ticket(
        &self,
        id: EndpointId,
        stream: &Arc<()>,
    ) -> Result<Option<[u8; 26]>> {
        use chacha20poly1305::aead::{OsRng, rand_core::RngCore};
        let mut lock = self.screen.0.lock().unwrap();
        let c = lock
            .as_mut()
            .filter(|c| c.live() && c.id == id && c.stream.ptr_eq(&Arc::downgrade(stream)))
            .context("Akış değişti")?;
        if !c.pointer
            || c.pending.is_some()
            || c.ticket
                .as_ref()
                .is_some_and(|(at, _)| at.elapsed() < Duration::from_millis(1200))
        {
            return Ok(None);
        }
        let mut packet = [0; 26];
        packet[0] = 3;
        packet[1] = u8::from(c.keyboard);
        OsRng
            .try_fill_bytes(&mut packet[2..])
            .map_err(|_| anyhow::anyhow!("Rastgele değer yok"))?;
        c.ticket = Some((Instant::now(), data_encoding::HEXLOWER.encode(&packet[2..])));
        Ok(Some(packet))
    }
    #[cfg(any(windows, test, target_os = "android"))]
    pub(crate) fn video_feedback(&self) -> i32 {
        let mut lock = self.screen.0.lock().unwrap();
        let Some(c) = lock.as_mut().filter(|c| c.live() && c.frame.is_none()) else {
            return -1;
        };
        c.video.as_mut().map_or(0, video::Feed::feedback)
    }

    #[cfg(any(test, windows, target_os = "android"))]
    pub(crate) fn video_packet(&self, data: Vec<u8>) -> Result<()> {
        let mut lock = self.screen.0.lock().unwrap();
        let c = lock
            .as_mut()
            .filter(|c| c.live() && c.frame.is_none())
            .context("Video oturumu kapalı")?;
        if data.first() == Some(&0) {
            c.pending = None;
            c.ticket = None;
        }
        video::Feed::push(&mut c.video, data)
    }

    #[cfg(any(target_os = "android", windows, test))]
    pub(crate) fn start_screen(&self, id: EndpointId) -> Result<()> {
        let stop = self.lease(id)?.child_token();
        ensure!(
            !self.state.lock().unwrap().session.support(id),
            "Destek cihazına ekran açılamaz"
        );
        let mut cast = self.screen.0.lock().unwrap();
        ensure!(
            !cast.as_ref().is_some_and(Cast::live),
            "Önce mevcut paylaşımı durdurun"
        );
        *cast = Some(Cast {
            id,
            stop,
            until: Instant::now() + Duration::from_secs(300),
            pointer: false,
            keyboard: false,
            ticket: None,
            pending: None,
            video: None,
            sound: None,
            audio: None,
            stream: Default::default(),
            frame: None,
        });
        Ok(())
    }
    #[cfg(any(target_os = "android", windows, test))]
    pub(crate) fn screen_image(&self, jpeg: Vec<u8>) -> Result<()> {
        ensure!(
            jpeg.len() <= 650_000 && jpeg.starts_with(b"\xff\xd8\xff"),
            "Geçersiz kare"
        );
        let mut lock = self.screen.0.lock().unwrap();
        let session = lock
            .as_mut()
            .filter(|c| c.live())
            .context("Oturum kapalı")?;
        session.frame = Some((Instant::now(), jpeg));
        Ok(())
    }
    pub(crate) fn stop_screen(&self) {
        if let Some(cast) = self.screen.0.lock().unwrap().take() {
            cast.stop.cancel();
        }
    }
    pub(crate) fn viewer(&self) -> Option<String> {
        self.screen
            .0
            .lock()
            .unwrap()
            .as_ref()
            .filter(|c| c.live())
            .map(|s| s.id.to_string())
    }
    // Local only. A late OS callback must not enter a different cast.
    #[cfg(any(test, windows, target_os = "android"))]
    pub(crate) fn allow_audio(&self, id: EndpointId) -> Result<u64> {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let mut state = self.screen.0.lock().unwrap();
        let c = state
            .as_mut()
            .filter(|c| c.live() && c.id == id && c.frame.is_none() && c.video.is_none())
            .context("Ses oturumu yok")?;
        let serial = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        c.sound = Some(serial);
        Ok(serial)
    }
    #[cfg(any(test, windows, target_os = "android"))]
    pub(crate) fn system_audio(&self, serial: u64, pcm: &[u8]) -> bool {
        let state = self.screen.0.lock().unwrap();
        let Some(c) = state
            .as_ref()
            .filter(|c| c.live() && c.sound == Some(serial))
        else {
            return false;
        };
        let Some(tx) = c.audio.as_ref().filter(|tx| !tx.is_closed()) else {
            return false;
        };
        if pcm.is_empty() {
            return true;
        }
        if pcm.len() != video::SAMPLES {
            return false;
        }
        // Real-time callbacks never block on the network.
        if tx.capacity() > 0 {
            let _ = tx.try_send(pcm.to_vec());
        }
        true
    }
    // Only the local capture adapter can opt in. A peer cannot upgrade a view.
    #[cfg(any(target_os = "android", windows, test))]
    pub(crate) fn allow_pointer(&self, id: EndpointId, keyboard: bool) -> Result<()> {
        let mut lock = self.screen.0.lock().unwrap();
        let cast = lock
            .as_mut()
            .filter(|c| c.live() && c.id == id)
            .context("Paylaşım yok")?;
        cast.pointer = true;
        cast.keyboard = keyboard;
        Ok(())
    }
    pub(super) fn view(&self, id: EndpointId) -> Result<Value> {
        use chacha20poly1305::aead::{OsRng, rand_core::RngCore};
        let mut lock = self.screen.0.lock().unwrap();
        let c = lock
            .as_mut()
            .filter(|c| c.live() && c.id == id)
            .context("İzleme izni yok")?;
        let (at, image) = c
            .frame
            .as_ref()
            .filter(|(at, _)| at.elapsed() < Duration::from_secs(3))
            .context("Güncel kare yok")?;
        if c.pointer && at.elapsed() < Duration::from_millis(1500) && c.pending.is_none() {
            let mut random = [0u8; 24];
            OsRng
                .try_fill_bytes(&mut random)
                .map_err(|_| anyhow::anyhow!("Rastgele değer yok"))?;
            c.ticket = Some((*at, data_encoding::HEXLOWER.encode(&random)));
        } else {
            c.ticket = None;
        }
        Ok(
            json!({"image":data_encoding::BASE64.encode(image),"ticket":c.ticket.as_ref().map(|t|&t.1),"keyboard":c.keyboard}),
        )
    }
    pub(super) fn input(&self, id: EndpointId, req: &Value) -> Result<Value> {
        let mut lock = self.screen.0.lock().unwrap();
        let c = lock
            .as_mut()
            .filter(|c| c.live() && c.id == id && c.pointer && Self::current_stream(c))
            .context("Giriş izni yok")?;
        let (at, ticket) = c.ticket.take().context("Yeni kare gerekli")?;
        ensure!(
            at.elapsed() < Duration::from_secs(2) && field(req, "ticket")? == ticket,
            "Kare geçersiz"
        );
        let event = match field(req, "kind")? {
            "gesture" => {
                let coordinates = req["points"].as_array().context("Koordinatlar eksik")?;
                ensure!(
                    coordinates.len() == 4
                        && coordinates
                            .iter()
                            .all(|n| n.as_u64().is_some_and(|v| (1..10000).contains(&v))),
                    "Görüntü sınırları dışında"
                );
                json!({"points":coordinates})
            }
            "text" if c.keyboard => {
                let text = field(req, "text")?;
                ensure!(
                    !text.is_empty() && text.len() <= 256 && !text.chars().any(char::is_control),
                    "Yalnız kısa, düz metin"
                );
                json!({"text":text})
            }
            _ => bail!("Giriş türü desteklenmiyor"),
        };
        ensure!(c.pending.is_none(), "Giriş bekliyor");
        c.pending = Some((at, event));
        Ok(json!(true))
    }
    #[cfg(any(target_os = "android", windows, test))]
    pub(crate) fn take_input(&self) -> Option<Value> {
        let mut lock = self.screen.0.lock().unwrap();
        let c = lock
            .as_mut()
            .filter(|c| c.live() && c.pointer && Self::current_stream(c))?;
        c.pending
            .take()
            .filter(|(at, _)| at.elapsed() < Duration::from_secs(2))
            .map(|p| p.1)
    }
    pub(super) fn frame(&self, id: EndpointId) -> Result<Value> {
        let lock = self.screen.0.lock().unwrap();
        let cast = lock
            .as_ref()
            .filter(|c| c.live() && c.id == id)
            .context("Ekran izni yok")?;
        let (_, frame) = cast
            .frame
            .as_ref()
            .filter(|(at, _)| at.elapsed() < Duration::from_secs(3))
            .context("Güncel kare yok")?;
        Ok(json!(data_encoding::BASE64.encode(frame)))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn viewer_scope() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let a = super::super::tests::device(tmp.path().join("a")).await?;
        let b = super::super::tests::device(tmp.path().join("b")).await?;
        assert!(a.start_screen(b.id).is_err());
        a.remember(b.id)?;
        b.remember(a.id)?;
        b.hint(a.id, a.address());
        a.start_screen(b.id)?;
        let sample = b"\xff\xd8\xfftest";
        a.screen_image(sample.to_vec())?;
        assert!(a.frame(a.id).is_err());
        let v = b
            .command(json!({"op":"frame","peer":a.id.to_string()}))
            .await?;
        assert_eq!(v, data_encoding::BASE64.encode(sample));
        let get = || b.command(json!({"op":"view","peer":a.id.to_string()}));
        assert!(get().await?["ticket"].is_null());
        a.allow_pointer(b.id, false)?;
        let ticket = get().await?["ticket"].clone();
        let event = json!({"op":"input","peer":a.id.to_string(),"ticket":ticket,"kind":"gesture","points":[450,1000,5000,300]});
        assert!(a.input(a.id, &event).is_err());
        b.command(event.clone()).await?;
        assert!(a.input(b.id, &event).is_err());
        assert_eq!(a.take_input().unwrap()["points"], event["points"]);
        assert!(a.take_input().is_none());
        let mut invalid = event.clone();
        invalid["ticket"] = get().await?["ticket"].clone();
        invalid["points"][0] = json!(10000);
        assert!(a.input(b.id, &invalid).is_err());
        let mut text = json!({"kind":"text","ticket":get().await?["ticket"],"text":"Çığ şİöü"});
        assert!(a.input(b.id, &text).is_err());
        a.allow_pointer(b.id, true)?;
        text["ticket"] = get().await?["ticket"].clone();
        a.input(b.id, &text)?;
        assert_eq!(a.take_input().unwrap()["text"], "Çığ şİöü");
        text["ticket"] = get().await?["ticket"].clone();
        a.input(b.id, &text)?;
        a.stop_screen();
        assert!(a.take_input().is_none());
        assert!(a.frame(b.id).is_err());
        a.start_screen(b.id)?;
        a.command(json!({"op":"revoke","peer":b.id.to_string()}))
            .await?;
        assert!(a.screen_image(sample.to_vec()).is_err());
        for n in [a, b] {
            n.endpoint().close().await;
            n.store.shutdown().await?;
        }
        Ok(())
    }
}
