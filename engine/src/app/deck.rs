// TaigaLabs adaptation of PhoneBox MacroFlow.cs (MIT, Ersin KOÇ 2026).
// Local profiles only. Never interpret shell, executable paths or arbitrary keys.
use super::*;
use serde::{Deserialize, Serialize};

const KEYS: [&str; 6] = ["up", "down", "play", "pause", "next", "previous"];
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Profile {
    name: String,
    steps: Vec<String>,
}

impl Profile {
    fn evaluate(&self, muted: bool) -> Result<Vec<String>> {
        ensure!(
            (1..=32).contains(&self.name.trim().chars().count())
                && !self.name.chars().any(char::is_control),
            "Geçersiz profil adı"
        );
        ensure!((1..=12).contains(&self.steps.len()), "En fazla 12 adım");
        // Validate even skipped branches before executing a single action.
        let mut stack: Vec<(bool, bool)> = vec![];
        let mut active = true;
        let mut actions = vec![];
        let mut total = 0;
        for raw in &self.steps {
            let word = raw.trim().trim_end_matches(':').trim().to_ascii_lowercase();
            match word.as_str() {
                "if:muted" | "if:!muted" => {
                    ensure!(stack.len() < 3, "Koşul derinliği en fazla üç");
                    stack.push((active, false));
                    active &= muted != word.contains('!');
                }
                "else" => {
                    let (outer, seen) = stack.last_mut().context("Eşleşmeyen aksi halde")?;
                    ensure!(!*seen, "Tekrarlanan aksi halde");
                    *seen = true;
                    active = *outer && !active;
                }
                "endif" => active = stack.pop().context("Eşleşmeyen koşul sonu")?.0,
                action => {
                    ensure!(KEYS.contains(&action), "Medya eylemi desteklenmiyor");
                    total += 1;
                    if active {
                        actions.push(action.to_owned());
                    }
                }
            }
        }
        ensure!(
            stack.is_empty() && total > 0,
            "Koşulları ve eylemleri denetleyin"
        );
        Ok(actions)
    }
}

pub(super) struct Request {
    pub(super) id: EndpointId,
    action: String,
    nonce: String,
    at: Instant,
    lease: CancellationToken,
}
impl State {
    pub(super) fn media_prompt(&mut self) -> Value {
        self.media_pending.take_if(|r| {
            !self.visible
                || self.offline
                || r.lease.is_cancelled()
                || r.at.elapsed() >= Duration::from_secs(30)
        });
        self.media_pending
            .as_ref()
            .map(|r| json!({"peer":r.id.to_string(),"action":r.action,"nonce":r.nonce}))
            .unwrap_or(Value::Null)
    }
}
impl Node {
    pub(super) fn request_media(&self, id: EndpointId, req: &Value) -> Result<Value> {
        use chacha20poly1305::aead::{OsRng, rand_core::RngCore};
        let action = field(req, "action")?;
        ensure!(KEYS.contains(&action), "Medya işlemi geçersiz");
        let mut s = self.state.lock().unwrap();
        ensure!(
            s.visible && !s.offline && !s.session.support(id),
            "Medya kapalı"
        );
        ensure!(s.media_prompt().is_null(), "Onay bekleniyor");
        let access = s
            .access
            .get(&id)
            .filter(|a| a.media)
            .context("Medya izni yok")?;
        let mut random = [0u8; 16];
        OsRng
            .try_fill_bytes(&mut random)
            .map_err(|_| anyhow::anyhow!("İstek üretilemedi"))?;
        s.media_pending = Some(Request {
            id,
            action: action.into(),
            nonce: data_encoding::HEXLOWER.encode(&random),
            at: Instant::now(),
            lease: access.lease.clone(),
        });
        s.notice(
            id,
            "Medya",
            "Medya isteği için kontrol panelinde onay gerekiyor",
        );
        Ok(json!(true))
    }
    pub(super) fn decide_media(&self, v: &Value) -> Result<Value> {
        let mut s = self.state.lock().unwrap();
        ensure!(!s.media_prompt().is_null(), "İstek sona erdi");
        let nonce = field(v, "nonce")?;
        let r = s
            .media_pending
            .take_if(|r| r.nonce == nonce)
            .context("İstek geçersiz")?;
        ensure!(
            !s.session.support(r.id) && s.access.get(&r.id).is_some_and(|a| a.media),
            "Yetki kaldırıldı"
        );
        Ok(if v["confirm"] == true {
            json!(r.action)
        } else {
            Value::Null
        })
    }
    pub(super) fn profiles(&self, v: &Value) -> Result<Value> {
        ensure!(self.state.lock().unwrap().visible, "Ön planda açın");
        let _guard = self.places_lock.lock().unwrap();
        let path = self.home.join("profiles-v1.json");
        let mut items: Vec<Profile> = if path.try_exists()? {
            let meta = std::fs::symlink_metadata(&path)?;
            ensure!(
                meta.is_file() && meta.len() <= 32768,
                "Profil dosyası geçersiz"
            );
            serde_json::from_reader(std::fs::File::open(&path)?)?
        } else {
            Vec::new()
        };
        ensure!(items.len() <= 12, "Profil sınırı");
        for item in &items {
            item.evaluate(false)?;
        }
        let action = field(v, "action")?;
        if action == "list" {
            return Ok(json!(items));
        }
        if action == "play" {
            let name = field(v, "name")?;
            let p = items
                .iter()
                .find(|p| p.name == name)
                .context("Profil bulunamadı")?;
            return Ok(json!(
                p.evaluate(v["muted"].as_bool().context("Ses durumu gerekli")?)?
            ));
        }
        ensure!(v["confirm"] == true, "Yerel onay gerekli");
        match action {
            "add" => {
                let p: Profile = serde_json::from_value(v["profile"].clone())?;
                p.evaluate(false)?;
                ensure!(
                    items.len() < 12 && !items.iter().any(|x| x.name == p.name),
                    "Profil mevcut veya sınır dolu"
                );
                items.push(p);
            }
            "delete" => {
                let name = field(v, "name")?;
                items.retain(|p| p.name != name);
            }
            _ => bail!("Geçersiz işlem"),
        }
        ensure!(
            serde_json::to_vec(&items)?.len() <= 32768,
            "Profil alanı dolu"
        );
        jobs::save(&path, &items)?;
        Ok(json!(items))
    }
}

#[cfg(test)]
#[test]
fn macro_flow() -> Result<()> {
    let profile = |steps: &[&str]| Profile {
        name: "Medya".into(),
        steps: steps.iter().map(|s| s.to_string()).collect(),
    };
    let p = profile(&[
        "if:!muted",
        "play",
        "else",
        "if:muted",
        "pause",
        "endif",
        "endif",
        "down",
    ]);
    assert_eq!(p.evaluate(false)?, ["play", "down"]);
    assert_eq!(p.evaluate(true)?, ["pause", "down"]);
    for bad in [
        &["else"][..],
        &["if:muted", "exec", "endif"],
        &["if:muted", "play"],
        &["if:muted", "down", "else", "else", "endif"],
    ] {
        assert!(profile(bad).evaluate(false).is_err());
    }
    Ok(())
}

#[cfg(test)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn one_time_media() -> Result<()> {
    let t = tempfile::tempdir()?;
    let a = super::tests::device(t.path().join("a")).await?;
    let b = super::tests::device(t.path().join("b")).await?;
    a.remember(b.id)?;
    b.remember(a.id)?;
    b.hint(a.id, a.address());
    let ask = || b.command(json!({"op":"mediaRequest","peer":a.id.to_string(),"action":"pause"}));
    assert!(ask().await.is_err());
    let mut grant =
        json!({"op":"permission","peer":b.id.to_string(),"kind":"media","enabled":true});
    a.command(grant.clone()).await?;
    assert!(a.request_media(b.id, &json!({"action":"mic"})).is_err());
    ask().await?;
    let mut accept = json!({"op":"decideMedia","confirm":true,"nonce":a.command(json!({"op":"state"})).await?["media"]["nonce"]});
    assert!(b.trusted(a.id, accept.clone(), WAIT).await.is_err());
    assert_eq!(a.command(accept.clone()).await?, "pause");
    assert!(a.command(accept.clone()).await.is_err());
    ask().await?;
    accept["nonce"] = a.command(json!({"op":"state"})).await?["media"]["nonce"].clone();
    grant["enabled"] = json!(false);
    a.command(grant).await?;
    assert!(a.command(accept).await.is_err());
    let save = json!({"op":"profiles","action":"add","profile":{"name":"Sessiz","steps":["pause","down"]},"confirm":true});
    a.command(save).await?;
    assert_eq!(
        a.command(json!({"op":"profiles","action":"play","name":"Sessiz","muted":false}))
            .await?,
        json!(["pause", "down"])
    );
    for n in [a, b] {
        n.endpoint().close().await;
        n.store.shutdown().await?;
    }
    Ok(())
}
