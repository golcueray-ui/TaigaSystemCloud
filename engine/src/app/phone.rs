// Local, time-limited handoff to the OS dialer/composer. No call or SMS permission.
use super::*;
use chacha20poly1305::aead::{OsRng, rand_core::RngCore};

pub(super) struct Draft {
    pub id: EndpointId,
    at: Instant,
    nonce: String,
    body: Value,
    session: CancellationToken,
}

fn draft(req: &Value) -> Result<Value> {
    let number = field(req, "number")?;
    let digits = number.strip_prefix('+').unwrap_or(number);
    ensure!(
        (7..=15).contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_digit()),
        "Tek telefon numarası gerekli"
    );
    let text = req["text"].as_str().unwrap_or("");
    let kind = field(req, "kind")?;
    match kind {
        "dial" => ensure!(text.is_empty(), "Arama metni olamaz"),
        "sms" => ensure!(
            !text.trim().is_empty()
                && text.len() <= 640
                && !otp::is_otp_clip(text)
                && !text.chars().any(|c| c.is_control()
                    || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')),
            "Mesaj uzun, hassas veya geçersiz"
        ),
        _ => bail!("Yalnız taslak destekleniyor"),
    }
    Ok(json!({"kind":kind,"number":number,"text":text}))
}

fn counts(req: &Value) -> Result<Vec<String>> {
    let rows = req["rows"].as_array().context("Uygulama seçin")?;
    ensure!((1..=12).contains(&rows.len()), "En çok 12 uygulama");
    let mut messages = vec![];
    for row in rows {
        let app = field(row, "app")?;
        let total = row["count"].as_u64().context("Sayaç eksik")?;
        ensure!(
            (1..=500).contains(&total)
                && app.len() <= 128
                && app.contains('.')
                && app.split('.').all(|part| !part.is_empty()
                    && part.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')),
            "Bildirim özeti geçersiz"
        );
        messages.push(format!("{app} · {total} açık bildirim"));
    }
    Ok(messages)
}

impl State {
    pub(super) fn phone_prompt(&mut self) -> Value {
        self.draft.take_if(|r| {
            !self.visible
                || self.offline
                || r.session.is_cancelled()
                || r.at.elapsed() >= Duration::from_secs(60)
        });
        self.draft.as_ref().map_or(
            Value::Null,
            |d| json!({"peer":d.id.to_string(),"nonce":d.nonce,"kind":d.body["kind"]}),
        )
    }
}

impl Node {
    pub(super) fn propose_phone(&self, id: EndpointId, req: &Value) -> Result<Value> {
        ensure!(cfg!(any(test, target_os = "android")), "Android gerekli");
        let body = draft(req)?;
        let mut s = self.state.lock().unwrap();
        ensure!(
            s.visible && !s.offline && !s.session.support(id) && s.phone_prompt().is_null(),
            "Telefon uygun değil"
        );
        let a = s
            .access
            .get(&id)
            .filter(|a| a.phone)
            .context("Telefon izni yok")?;
        let mut key = [0u8; 16];
        OsRng
            .try_fill_bytes(&mut key)
            .map_err(|_| anyhow::anyhow!("Rastgele kimlik hatası"))?;
        s.draft = Some(Draft {
            id,
            body,
            at: Instant::now(),
            nonce: data_encoding::HEXLOWER.encode(&key),
            session: a.lease.clone(),
        });
        Ok(json!(true))
    }
    pub(super) fn decide_phone(&self, req: &Value) -> Result<Value> {
        ensure!(self.viewer().is_none(), "Önce ekran paylaşımını durdurun");
        let mut s = self.state.lock().unwrap();
        ensure!(!s.phone_prompt().is_null(), "Taslak sona erdi");
        let d = s
            .draft
            .as_ref()
            .filter(|d| req["nonce"] == d.nonce)
            .context("Taslak değişti")?;
        ensure!(
            !s.session.support(d.id) && s.access.get(&d.id).is_some_and(|a| a.phone),
            "İzin kaldırıldı"
        );
        if req["preview"] == true {
            return Ok(d.body.clone());
        }
        let data = s.draft.take().context("Taslak yok")?;
        Ok(if req["confirm"] == true {
            data.body
        } else {
            Value::Null
        })
    }
    pub(super) fn incoming_counts(&self, id: EndpointId, req: &Value) -> Result<Value> {
        let messages = counts(req)?;
        let mut s = self.state.lock().unwrap();
        ensure!(
            s.visible
                && !s.offline
                && !s.session.support(id)
                && s.access.get(&id).is_some_and(|a| a.alerts),
            "Özet alımı kapalı"
        );
        for text in messages {
            s.notice(id, "Eş bildirimi", &text);
        }
        Ok(json!(true))
    }
    pub(super) async fn send_phone_data(&self, id: EndpointId, req: &Value) -> Result<Value> {
        ensure!(
            req["confirm"] == true && self.viewer().is_none() && self.state.lock().unwrap().visible,
            "Yerel onay gerekli"
        );
        let mut data = if req["op"] == "phoneDraft" {
            draft(req)?
        } else {
            counts(req)?;
            let rows: Vec<_> = req["rows"]
                .as_array()
                .unwrap()
                .iter()
                .map(|r| json!({"app":r["app"],"count":r["count"]}))
                .collect();
            json!({"rows":rows})
        };
        data["op"] = req["op"].clone();
        let (_, ack) = self.trusted(id, data, WAIT).await?;
        ensure!(ack == true, "İstek kabul edilmedi");
        Ok(json!(true))
    }
}

#[cfg(test)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn phone_control() -> Result<()> {
    let t = tempfile::tempdir()?;
    let a = super::tests::device(t.path().join("a")).await?;
    let b = super::tests::device(t.path().join("b")).await?;
    let password = iroh::SecretKey::generate().public().to_string();
    b.state
        .lock()
        .unwrap()
        .session
        .authenticate("setup", &password, "")?;
    a.remember(b.id)?;
    b.remember(a.id)?;
    a.hint(b.id, b.address());
    let sms = json!({"op":"phoneDraft","peer":b.id.to_string(),"kind":"sms","number":"+905551234567","text":"Görüşürüz","confirm":true});
    let summary = json!({"op":"alertCounts","peer":b.id.to_string(),"rows":[{"app":"org.example","count":3,"title":"private"}],"confirm":true});
    let set = |kind: &str, enabled: bool| {
        b.command(json!({"op":"permission","peer":a.id.to_string(),"kind":kind,"enabled":enabled}))
    };
    for r in [&sms, &summary] {
        assert!(a.command(r.clone()).await.is_err());
    }
    set("alerts", true).await?;
    a.command(summary.clone()).await?;
    assert!(
        !b.state
            .lock()
            .unwrap()
            .notifications
            .last()
            .unwrap()
            .to_string()
            .contains("private")
    );
    set("phone", true).await?;
    for bad in [
        "*1234567#",
        "1234567,8",
        "+1234567;9",
        "1234567?body=x",
        "112",
    ] {
        let mut r = sms.clone();
        r["number"] = json!(bad);
        assert!(draft(&r).is_err());
    }
    a.command(sms.clone()).await?;
    let ticket = || b.state.lock().unwrap().phone_prompt()["nonce"].clone();
    let approve =
        |nonce: Value| b.command(json!({"op":"phoneDecision","nonce":nonce,"confirm":true}));
    let first = ticket();
    assert!(approve(json!("fake")).await.is_err());
    set("phone", false).await?;
    set("phone", true).await?;
    assert!(approve(first).await.is_err());
    b.propose_phone(a.id, &sms)?;
    let current = ticket();
    assert_eq!(approve(current.clone()).await?["text"], "Görüşürüz");
    assert!(approve(current).await.is_err());
    b.propose_phone(a.id, &sms)?;
    let last = ticket();
    b.command(json!({"op":"visibility","visible":false}))
        .await?;
    b.command(json!({"op":"visibility","visible":true})).await?;
    assert!(approve(last).await.is_err());
    b.command(json!({"op":"role","peer":a.id.to_string(),"role":"support","confirm":true}))
        .await?;
    assert!(b.incoming_counts(a.id, &summary).is_err());
    assert!(b.propose_phone(a.id, &sms).is_err());
    for n in [a, b] {
        n.endpoint().close().await;
        n.store.shutdown().await?;
    }
    Ok(())
}
