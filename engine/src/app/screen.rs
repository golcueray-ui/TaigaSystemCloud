//! Ephemeral, read-only screen sessions. The OS capture adapter is the only producer.
use super::*;
#[derive(Default)]
pub(super) struct Screen(Mutex<Option<Cast>>);
struct Cast {
    id: EndpointId,
    stop: CancellationToken,
    until: Instant,
    frame: Option<(Instant, Vec<u8>)>,
}
impl Cast {
    fn live(&self) -> bool {
        !self.stop.is_cancelled() && Instant::now() < self.until
    }
}
impl Node {
    #[cfg(any(target_os = "android", test))]
    pub(crate) fn start_screen(&self, id: EndpointId) -> Result<()> {
        let stop = self.lease(id)?.child_token();
        let mut cast = self.screen.0.lock().unwrap();
        ensure!(
            !cast.as_ref().is_some_and(Cast::live),
            "Önce mevcut paylaşımı durdurun"
        );
        *cast = Some(Cast {
            id,
            stop,
            until: Instant::now() + Duration::from_secs(300),
            frame: None,
        });
        Ok(())
    }
    #[cfg(any(target_os = "android", test))]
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
    pub(super) fn viewer(&self) -> Option<String> {
        self.screen
            .0
            .lock()
            .unwrap()
            .as_ref()
            .filter(|c| c.live())
            .map(|s| s.id.to_string())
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
        a.stop_screen();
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
