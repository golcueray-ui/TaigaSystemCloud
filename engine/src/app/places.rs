//! Per-peer, per-area navigation hints. This file grants no file permissions.
use super::*;
use serde::{Deserialize, Serialize};

#[derive(Default, Serialize, Deserialize)]
struct Places {
    favorites: Vec<String>,
    recent: Vec<String>,
    history: bool,
}
type Book = BTreeMap<String, Places>;

impl Node {
    pub(super) fn places(&self, msg: &Value) -> Result<Value> {
        let peer = if msg["peer"].is_null() {
            None
        } else {
            Some(field(msg, "peer")?.parse::<EndpointId>()?)
        };
        if let Some(id) = peer {
            self.state.lock().unwrap().session.require(id)?;
        }
        let scope = match peer {
            Some(id) => id.to_string(),
            None => match field(msg, "area")? {
                s @ ("workspace" | "inbox" | "mirrors") => s.to_string(),
                _ => bail!("Klasör alanı geçersiz"),
            },
        };
        self.change_places(|book| {
            let p = book.entry(scope).or_default();
            let op = field(msg, "action")?;
            let path = msg["path"].as_str().unwrap_or_default();
            if !path.is_empty() {
                ensure!(path.len() <= 4096, "Konum uzun");
                for part in path.split('/') {
                    files::filename(part)?;
                }
            }
            let mut save = true;
            match op {
                "list" => save = false,
                "toggle" if !path.is_empty() => {
                    if let Some(i) = p.favorites.iter().position(|v| v == path) {
                        p.favorites.remove(i);
                    } else {
                        p.favorites.push(path.into());
                    }
                }
                "history" => {
                    p.history = msg["enabled"] == true;
                    if !p.history {
                        p.recent.clear();
                    }
                }
                "visit"
                    if p.history
                        && !path.is_empty()
                        && p.recent.first().is_none_or(|v| v != path) =>
                {
                    p.recent.retain(|v| v != path);
                    p.recent.insert(0, path.into());
                    p.recent.truncate(12);
                }
                "visit" => save = false,
                _ => bail!("Konum işlemi geçersiz"),
            }
            Ok((json!(p), save))
        })
    }
    pub(super) fn forget_places(&self, id: EndpointId) -> Result<()> {
        self.change_places(|book| Ok(((), book.remove(&id.to_string()).is_some())))
    }
    fn change_places<T>(&self, edit: impl FnOnce(&mut Book) -> Result<(T, bool)>) -> Result<T> {
        let _slot = self.places_lock.lock().unwrap();
        let file = self.home.join("places-v1.json");
        let mut book: Book = if file.try_exists()? {
            serde_json::from_reader(std::fs::File::open(&file)?)?
        } else {
            Book::default()
        };
        let (result, changed) = edit(&mut book)?;
        if changed {
            jobs::save(&file, &book)?;
        }
        Ok(result)
    }
}

#[cfg(test)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn navigation_privacy() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let n = super::tests::device(tmp.path().join("a")).await?;
    let id = iroh::SecretKey::generate().public();
    let mut req = json!({"op":"places","peer":id.to_string(),"action":"visit","path":"docs/rapor"});
    assert!(n.places(&req).is_err());
    n.remember(id)?;
    assert_eq!(n.places(&req)?["recent"], json!([]));
    req["action"] = json!("toggle");
    n.places(&req)?;
    req["action"] = json!("history");
    req["enabled"] = json!(true);
    n.places(&req)?;
    req["action"] = json!("visit");
    n.places(&req)?;
    let p = n.places(&req)?;
    assert_eq!(p["favorites"], json!(["docs/rapor"]));
    assert_eq!(p["recent"], p["favorites"]);
    req["path"] = json!("../escape");
    assert!(n.places(&req).is_err());
    n.command(json!({"op":"revoke","peer":id.to_string()}))
        .await?;
    n.remember(id)?;
    req["path"] = json!("");
    assert_eq!(n.places(&req)?["favorites"], json!([]));
    n.endpoint().close().await;
    n.store.shutdown().await?;
    Ok(())
}
