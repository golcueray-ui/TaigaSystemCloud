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
