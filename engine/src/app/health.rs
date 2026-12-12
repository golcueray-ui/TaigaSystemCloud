// Adapted from PhoneBox RuleEngine.cs and TemperatureRuleTests.cs, MIT,
// Copyright (c) 2026 Ersin KOÇ. engine/licenses/PhoneBox-MIT.txt
use super::*;

fn flags(m: &Value) -> Value {
    let mut warnings = Vec::new();
    let h = &m["health"];
    let low = |free: &Value, total: &Value| matches!((free.as_u64(),total.as_u64()),(Some(f),Some(t)) if t>0 && u128::from(f)*10<u128::from(t));
    if low(&m["free"], &m["total"]) {
        warnings.push("disk");
    }
    if low(&h["available"], &h["memory"]) {
        warnings.push("memory");
    }
    if h["battery"].as_u64().is_some_and(|n| n < 20) && h["charging"] == false {
        warnings.push("battery");
    }
    if h["temperature"]
        .as_i64()
        .is_some_and(|t| (400..=1000).contains(&t))
    {
        warnings.push("warm");
    }
    if h["thermal"].as_u64().is_some_and(|n| (3..=6).contains(&n)) {
        warnings.push("thermal");
    }
    json!(warnings)
}

impl Node {
    pub(super) async fn health_report(&self, req: &Value) -> Result<Value> {
        ensure!(self.state.lock().unwrap().visible, "Ön plan gerekli");
        let mut metrics = if req["peer"].is_null() {
            self.metrics()
        } else {
            let peer = field(req, "peer")?.parse()?;
            self.trusted(peer, json!({"op":"info"}), WAIT).await?.1
        };
        ensure!(metrics.is_object(), "Geçersiz cihaz raporu");
        let warnings = flags(&metrics);
        metrics["warnings"] = warnings;
        Ok(metrics)
    }
}

#[test]
fn health_thresholds() {
    assert_eq!(flags(&json!({})), json!([]));
    let mut sample =
        json!({"total":100,"free":10,"health":{"temperature":399,"battery":12,"charging":true}});
    assert_eq!(flags(&sample), json!([]));
    sample["health"]["temperature"] = json!(400);
    sample["health"]["charging"] = json!(false);
    sample["free"] = json!(0);
    assert_eq!(flags(&sample), json!(["disk", "battery", "warm"]));
}
#[cfg(test)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn health_scope() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let a = super::tests::device(temp.path().join("a")).await?;
    let b = super::tests::device(temp.path().join("b")).await?;
    a.remember(b.id)?;
    b.remember(a.id)?;
    a.hint(b.id, b.address());
    let read = || a.command(json!({"op":"health","peer":b.id.to_string()}));
    assert!(read().await.is_err());
    b.command(json!({"op":"power","temperature":401,"thermal":4}))
        .await?;
    let grant = |yes: bool| {
        b.command(json!({"op":"permission","peer":a.id.to_string(),"kind":"info","enabled":yes}))
    };
    grant(true).await?;
    let data = read().await?;
    assert!(data["total"].as_u64().is_some());
    #[cfg(not(windows))]
    assert!(
        data["warnings"]
            .as_array()
            .unwrap()
            .contains(&json!("warm"))
    );
    grant(false).await?;
    assert!(read().await.is_err());
    for n in [a, b] {
        n.endpoint().close().await;
        n.store.shutdown().await?;
    }
    Ok(())
}
