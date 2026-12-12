//! TaigaLabs port of PhoneBox's gridForViewport, portraitSize, portraitLayout
//! and widget-driven measurement selection. Copyright (c) 2026 Ersin KOÇ.
//! MIT, see engine/licenses/PhoneBox-MIT.txt. No JS execution or shell actions.
use super::*;
use std::collections::BTreeSet;

const CARDS: &[&str] = &[
    "peers",
    "space",
    "memory",
    "cpu",
    "battery",
    "wifi",
    "transfer",
    "files",
    "apps",
    "backup",
    "video",
    "audio",
    "clipboard",
    "health",
    "migration",
];

fn columns(w: f64, h: f64) -> usize {
    if h > w * 1.05 && w.min(h) < 600. {
        6
    } else {
        12
    }
}

fn pack(keys: &[String], cols: usize) -> Value {
    let mut occupied = [[false; 12]; 48];
    let mut cells = Vec::new();
    let mut rows = 0;
    for key in keys {
        let width = match key.as_str() {
            "transfer" => 12,
            "files" | "apps" | "backup" | "video" | "audio" | "clipboard" => 3,
            _ => 6,
        };
        let w = width.min(cols);
        let h = (width * 2).div_ceil(w);
        'search: for y in 0..=48 - h {
            for x in 0..=cols - w {
                if occupied[y..y + h]
                    .iter()
                    .any(|row| row[x..x + w].contains(&true))
                {
                    continue;
                }
                for row in &mut occupied[y..y + h] {
                    row[x..x + w].fill(true);
                }
                cells.push(json!({"key":key,"x":x,"y":y,"w":w,"h":h}));
                rows = rows.max(y + h);
                break 'search;
            }
        }
    }
    json!({"rows":rows,"cols":cols,"cells":cells})
}

fn validate(keys: &[String]) -> Result<()> {
    ensure!(
        !keys.is_empty()
            && keys.len() <= CARDS.len()
            && keys.iter().collect::<BTreeSet<_>>().len() == keys.len()
            && keys.iter().all(|k| CARDS.contains(&k.as_str())),
        "Panel öğeleri geçersiz"
    );
    Ok(())
}

impl Node {
    pub(super) fn panel(&self, req: &Value) -> Result<Value> {
        let path = self.home.join("dashboard-v1.json");
        let keys: Vec<String> = if let Some(items) = req.get("keys") {
            let proposed = serde_json::from_value::<Vec<String>>(items.clone())?;
            validate(&proposed)?;
            jobs::save(&path, &proposed)?;
            proposed
        } else if path.try_exists()? {
            ensure!(
                std::fs::metadata(&path)?.len() <= 4096,
                "Panel kaydı çok büyük"
            );
            serde_json::from_reader(std::fs::File::open(&path)?)?
        } else {
            ["peers", "space", "files", "apps", "backup", "video"]
                .map(String::from)
                .to_vec()
        };
        validate(&keys)?;
        let cols = columns(
            req["width"].as_f64().context("Genişlik")?,
            req["height"].as_f64().context("Yükseklik")?,
        );
        let mut grid = pack(&keys, cols);
        // Adapted from AgentConfig.Widgets(enabledPagesOnly: true) and
        // NvidiaDemand.WidgetShown. No timer. Only the selected cards have a sample.
        let wants = |key: &str| keys.iter().any(|k| k == key);
        if self.state.lock().unwrap().visible {
            if wants("backup") {
                let path = self.home.join("last-backup.json");
                if std::fs::metadata(&path).is_ok_and(|m| m.len() <= 8192) {
                    grid["backup"] = std::fs::read(path)
                        .ok()
                        .and_then(|b| serde_json::from_slice(&b).ok())
                        .unwrap_or(Value::Null);
                }
            }
            if wants("space") {
                grid["free"] = json!(fs2::available_space(&self.home).ok());
                grid["total"] = json!(fs2::total_space(&self.home).ok());
            }
            let health = wants("cpu") || wants("battery") || wants("memory") || wants("wifi");
            if health {
                #[cfg(windows)]
                {
                    grid["health"] = super::devices::windows_health(
                        wants("cpu"),
                        wants("memory"),
                        wants("battery"),
                    );
                }
                #[cfg(not(windows))]
                {
                    grid["health"] = self.automation.health();
                }
            }
        }
        grid["keys"] = json!(keys);
        Ok(grid)
    }
}

#[cfg(test)]
#[test]
fn phonebox_layout() -> Result<()> {
    assert_eq!(columns(390., 844.), 6);
    assert_eq!(columns(780., 360.), 12);
    assert_eq!(columns(800., 1200.), 12);
    assert!(validate(&["files".into(), "files".into()]).is_err());
    assert!(validate(&["exec".into()]).is_err());
    let list = ["peers", "apps", "files", "transfer", "space"].map(String::from);
    let grid = pack(&list, 6);
    assert_eq!(grid["cells"][2]["x"], 3);
    assert_eq!(grid["cells"][3]["y"], 4);
    assert_eq!(grid["cells"][3]["h"], 4);
    assert_eq!(grid["cells"][4]["y"], 8);
    Ok(())
}

#[cfg(test)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn demand_only() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let n = super::tests::device(tmp.path().join("a")).await?;
    let mut req = json!({"op":"panel","width":390,"height":844,"keys":["space","apps"]});
    assert!(n.command(req.clone()).await?["free"].is_u64());
    req["keys"] = json!(["apps"]);
    n.command(req.clone()).await?;
    req.as_object_mut().unwrap().remove("keys");
    let saved = n.command(req.clone()).await?;
    assert_eq!(saved["keys"], json!(["apps"]));
    assert!(saved.get("free").is_none() && saved.get("health").is_none());
    n.command(json!({"op":"visibility","visible":false}))
        .await?;
    req["keys"] = json!(["space", "memory"]);
    let hidden = n.command(req).await?;
    assert!(hidden.get("free").is_none() && hidden.get("health").is_none());
    n.endpoint().close().await;
    n.store.shutdown().await?;
    Ok(())
}
