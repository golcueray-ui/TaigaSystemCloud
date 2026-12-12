// SPDX-License-Identifier: MPL-2.0
//! TaigaLabs text-only port of NectarLink clipboard_history.rs. The local
//! operator selects every write. No image files, auto-paste or background read.
use super::*;
use chacha20poly1305::{
    KeyInit, XChaCha20Poly1305, XNonce,
    aead::{Aead, OsRng, rand_core::RngCore},
};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::io::Write;
use zeroize::Zeroizing;

const MAX_CLIPBOARD_HISTORY: usize = 50;
const MAX_CLIPBOARD_AGE_SECS: i64 = 7 * 86400;
const INDEX_FILE: &str = "clips-v1.enc";

#[derive(Serialize, Deserialize)]
struct ClipboardHistoryEntry {
    id: String,
    text: String,
    timestamp: i64,
    pinned: bool,
}
#[derive(Serialize, Deserialize, Default)]
struct StoredState {
    items: Vec<ClipboardHistoryEntry>,
    next_id: u64,
}
fn alloc_id(next_id: &mut u64) -> String {
    let id = *next_id;
    *next_id = next_id.saturating_add(1);
    format!("clip_{id:08}")
}

fn normalize_line_endings(text: &str) -> Cow<'_, str> {
    if !text.contains('\r') {
        return Cow::Borrowed(text);
    }
    Cow::Owned(text.replace("\r\n", "\n").replace('\r', "\n"))
}

fn same_text(a: &str, b: &str) -> bool {
    a == b || normalize_line_endings(a) == normalize_line_endings(b)
}

fn validate(text: &str) -> Result<()> {
    ensure!(
        !text.trim().is_empty() && text.len() <= 1024,
        "Pano metni en çok 1024 bayt olabilir"
    );
    ensure!(
        !text
            .chars()
            .any(|c| (c.is_control() && !matches!(c, '\n' | '\t' | '\r'))
                || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')),
        "Görünmez denetim karakteri"
    );
    ensure!(
        !otp::is_otp_clip(text) && otp::redact_one_time_codes(text, "•••") == text,
        "Doğrulama kodu paylaşılamaz veya saklanamaz"
    );
    Ok(())
}
impl StoredState {
    fn evict(&mut self, now: i64) {
        let cutoff = now.saturating_sub(MAX_CLIPBOARD_AGE_SECS);
        self.items.retain(|i| i.pinned || i.timestamp >= cutoff);
        self.items.sort_by(|a, b| {
            b.pinned
                .cmp(&a.pinned)
                .then_with(|| b.timestamp.cmp(&a.timestamp))
        });
        self.items.truncate(MAX_CLIPBOARD_HISTORY);
    }
    fn record_text(&mut self, text: &str, now: i64) -> Result<()> {
        validate(text)?;
        self.evict(now);
        // Keep the same stable ID and pin when copying from a CRLF platform.
        let mut item = if let Some(pos) = self.items.iter().position(|i| same_text(&i.text, text)) {
            self.items.remove(pos)
        } else {
            ensure!(
                self.items.len() < MAX_CLIPBOARD_HISTORY || self.items.iter().any(|i| !i.pinned),
                "Sabitlenen kayıt sınırı"
            );
            ClipboardHistoryEntry {
                id: alloc_id(&mut self.next_id),
                text: text.to_owned(),
                pinned: false,
                timestamp: now,
            }
        };
        item.timestamp = now;
        self.items.insert(0, item);
        self.evict(now);
        Ok(())
    }
}

impl Node {
    pub(super) fn offer_clip(&self, id: EndpointId, v: &Value) -> Result<Value> {
        let mut s = self.state.lock().unwrap();
        ensure!(
            s.visible && !s.offline && !s.session.support(id),
            "Pano kapalı"
        );
        let access = s.access.get_mut(&id).context("Eş yok")?;
        access.clip = None;
        if v["cancel"] != true {
            ensure!(v["confirm"] == true, "Yerel onay gerekli");
            let text = field(v, "text")?;
            validate(text)?;
            access.clip = Some((Instant::now(), Zeroizing::new(text.to_owned())));
        }
        Ok(Value::Null)
    }
    pub(super) fn take_clip(&self, id: EndpointId) -> Result<Value> {
        let mut s = self.state.lock().unwrap();
        ensure!(
            s.visible && !s.offline && !s.session.support(id),
            "Pano kapalı"
        );
        let (at, text) = s
            .access
            .get_mut(&id)
            .and_then(|a| a.clip.take())
            .context("Paylaşım yok")?;
        ensure!(
            at.elapsed() < Duration::from_secs(60),
            "Pano izni sona erdi"
        );
        Ok(json!(text.as_str()))
    }
    pub(super) async fn request_clip(&self, id: EndpointId) -> Result<Value> {
        let reply = self.trusted(id, json!({"op":"clip"}), WAIT).await?.1;
        validate(reply.as_str().context("Geçersiz pano")?)?;
        Ok(reply)
    }
    pub(super) fn history(&self, v: &Value) -> Result<Value> {
        let _slot = self.history_lock.lock().unwrap();
        let secret = {
            let s = self.state.lock().unwrap();
            ensure!(s.visible, "Ön planda açın");
            Zeroizing::new(s.session.key().to_bytes())
        };
        let key = Zeroizing::new(blake3::derive_key(
            "tr.taigalabs.cloud clipboard history v1",
            secret.as_ref(),
        ));
        let cipher = XChaCha20Poly1305::new((&*key).into());
        let file = self.home.join(INDEX_FILE);
        let mut state: StoredState = if file.try_exists()? {
            let meta = std::fs::symlink_metadata(&file)?;
            ensure!(
                meta.is_file() && (40..=512 * 1024).contains(&meta.len()),
                "Pano dosyası geçersiz"
            );
            let bytes = std::fs::read(&file)?;
            ensure!(bytes.len() >= 40, "Eksik pano kaydı");
            let plain = Zeroizing::new(
                cipher
                    .decrypt(XNonce::from_slice(&bytes[..24]), &bytes[24..])
                    .map_err(|_| anyhow::anyhow!("Pano bütünlüğü doğrulanamadı"))?,
            );
            serde_json::from_slice(&plain)?
        } else {
            StoredState::default()
        };
        let now = jobs::now() as i64;
        let count = state.items.len();
        state.evict(now);
        let mut save = count != state.items.len();
        match field(v, "action")? {
            "list" => {}
            "save" if v["confirm"] == true => {
                state.record_text(field(v, "text")?, now)?;
                save = true;
            }
            "pin" => {
                let id = field(v, "id")?;
                let item = state
                    .items
                    .iter_mut()
                    .find(|i| i.id == id)
                    .context("Kayıt yok")?;
                item.pinned = !item.pinned;
                state.evict(now);
                save = true;
            }
            "delete" if v["confirm"] == true => {
                let id = field(v, "id")?;
                state.items.retain(|i| i.id != id);
                save = true;
            }
            "clear" if v["confirm"] == true => {
                state.items.clear();
                save = true;
            }
            _ => bail!("İşlem veya onay geçersiz"),
        }
        if save {
            let mut nonce = [0; 24];
            OsRng
                .try_fill_bytes(&mut nonce)
                .map_err(|_| anyhow::anyhow!("Rastgele değer yok"))?;
            let plain = Zeroizing::new(serde_json::to_vec(&state)?);
            let bytes = cipher
                .encrypt(XNonce::from_slice(&nonce), plain.as_slice())
                .map_err(|_| anyhow::anyhow!("Pano şifrelenemedi"))?;
            let mut tmp = tempfile::NamedTempFile::new_in(&self.home)?;
            tmp.write_all(&nonce)?;
            tmp.write_all(&bytes)?;
            tmp.as_file().sync_all()?;
            tmp.persist(file)?;
        }
        Ok(json!(state.items))
    }
}

#[cfg(test)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn encrypted_clip_scope() -> Result<()> {
    let t = tempfile::tempdir()?;
    let a = super::tests::device(t.path().join("a")).await?;
    let b = super::tests::device(t.path().join("b")).await?;
    a.remember(b.id)?;
    b.remember(a.id)?;
    b.hint(a.id, a.address());
    let mut offer =
        json!({"op":"offerClip","peer":b.id.to_string(),"text":"özel pano metni","confirm":true});
    assert!(b.request_clip(a.id).await.is_err());
    a.command(offer.clone()).await?;
    assert_eq!(b.request_clip(a.id).await?, offer["text"]);
    assert!(b.request_clip(a.id).await.is_err());
    assert!(
        b.trusted(a.id, json!({"op":"history","action":"list"}), WAIT)
            .await
            .is_err()
    );
    let save = json!({"op":"history","action":"save","confirm":true,"text":offer["text"]});
    let first = a.command(save.clone()).await?;
    let path = a.home.join(INDEX_FILE);
    let mut data = std::fs::read(&path)?;
    assert!(!String::from_utf8_lossy(&data).contains("pano metni"));
    assert_eq!(a.command(save.clone()).await?[0]["id"], first[0]["id"]);
    offer["text"] = json!("İstanbul doğrulama kodunuz 482913");
    assert!(a.command(offer.clone()).await.is_err());
    assert!(
        a.history(&json!({"action":"save","confirm":true,"text":"123456"}))
            .is_err()
    );
    std::fs::write(b.home.join(INDEX_FILE), &data)?;
    assert!(b.command(save.clone()).await.is_err());
    data[30] ^= 1;
    std::fs::write(&path, &data)?;
    assert!(a.command(save).await.is_err());
    assert_eq!(std::fs::read(path)?, data);
    for n in [a, b] {
        n.endpoint().close().await;
        n.store.shutdown().await?;
    }
    Ok(())
}

#[test]
fn retention_and_pins() -> Result<()> {
    let mut s = StoredState::default();
    s.record_text("test\nline", 1)?;
    s.record_text("test\r\nline", 2)?;
    assert_eq!(s.items.len(), 1);
    s.items[0].pinned = true;
    for i in 1..=55 {
        s.record_text(&format!("örnek {i}"), 3)?;
    }
    assert_eq!(s.items.len(), 50);
    s.evict(MAX_CLIPBOARD_AGE_SECS + 5);
    assert_eq!(s.items.len(), 1);
    assert!(s.items[0].pinned);
    Ok(())
}
