//! Session-only intake. Peers can propose but never approve, select paths, or execute content.
use super::*;
use reqwest::{Url, header};
use std::{
    io::{Read, Seek, Write},
    net::Ipv4Addr,
};
use tempfile::NamedTempFile;

fn parse(raw: &str) -> Result<Url> {
    ensure!(
        raw.len() <= 2048 && !raw.contains(['\\', '@']) && !raw.chars().any(char::is_control),
        "Geçersiz URL"
    );
    let u = Url::parse(raw)?;
    ensure!(
        u.scheme() == "https"
            && u.port_or_known_default() == Some(443)
            && u.domain()
                .is_some_and(|d| d.contains('.') && !d.ends_with('.') && !d.ends_with(".local"))
            && u.fragment().is_none()
            && u.username().is_empty()
            && u.password().is_none(),
        "Yalnız genel HTTPS adresi"
    );
    Ok(u)
}
fn public(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();
    !ip.is_private()
        && !ip.is_link_local()
        && !ip.is_documentation()
        && !ip.is_loopback()
        && a != 0
        && a < 224
        && !(a == 100 && (64..128).contains(&b))
        && !(a == 192 && ((b == 0 && c == 0) || (b == 88 && c == 99)))
        && !(a == 198 && (b == 18 || b == 19))
}

struct Task {
    issuer: EndpointId,
    lease: CancellationToken,
    stop: CancellationToken,
    url: Url,
    name: String,
    hash: blake3::Hash,
    partial: Option<NamedTempFile>,
    status: &'static str,
    done: u64,
    total: u64,
    error: Option<String>,
    eta: Option<u64>,
}
#[derive(Default)]
pub(super) struct Intake {
    next: u64,
    items: BTreeMap<u64, Task>,
}
impl Intake {
    pub(super) fn stop_all(&mut self) {
        for j in self.items.values() {
            j.stop.cancel();
        }
        self.items.clear();
    }
    pub(super) fn report(&mut self) -> Value {
        self.items.retain(|_, j| !j.lease.is_cancelled());
        Value::Array(self.items.iter().map(|(id,j)|json!({"id":id,"peer":j.issuer.to_string(),"name":j.name,"url":j.url.as_str(),"hash":j.hash.to_hex().to_string(),"status":j.status,"done":j.done,"total":j.total,"error":j.error,"eta":j.eta})).collect())
    }
    fn add(&mut self, id: EndpointId, lease: CancellationToken, v: &Value) -> Result<Value> {
        self.items.retain(|_, j| !j.lease.is_cancelled());
        ensure!(
            self.items.len() < 12 && self.items.values().filter(|t| t.issuer == id).count() < 4,
            "İndirme kuyruğu dolu"
        );
        let name = field(v, "name")?;
        files::filename(name)?;
        ensure!(name.len() <= 150, "Uzun ad");
        let task = Task {
            issuer: id,
            lease,
            stop: CancellationToken::new(),
            url: parse(field(v, "url")?)?,
            name: name.into(),
            hash: blake3::Hash::from_hex(field(v, "hash")?)?,
            partial: None,
            status: "pending",
            done: 0,
            total: 0,
            error: None,
            eta: None,
        };
        self.next += 1;
        self.items.insert(self.next, task);
        Ok(json!(true))
    }
}
impl Node {
    pub(super) fn propose(&self, id: EndpointId, v: &Value) -> Result<Value> {
        let s = self.state.lock().unwrap();
        ensure!(!s.offline && s.visible, "Yerel onay gerekli");
        let lease = if id == self.id {
            CancellationToken::new()
        } else {
            let a = s.access.get(&id).context("Eş yok")?;
            ensure!(a.web && !s.session.support(id), "İndirme izni yok");
            a.lease.clone()
        };
        self.web.lock().unwrap().add(id, lease, v)
    }
    pub(super) fn web_control(&self, id: u64, op: &str) -> Result<Value> {
        let mut q = self.web.lock().unwrap();
        let j = q.items.get_mut(&id).context("İndirme yok")?;
        j.stop.cancel();
        if op == "webCancel" {
            q.items.remove(&id);
        }
        Ok(Value::Null)
    }
    pub(super) async fn web_run(&self, msg: Value) -> Result<Value> {
        let _slot = self
            .web_slot
            .try_acquire()
            .context("Başka bir indirme sürüyor")?;
        let id = msg["id"].as_u64().context("İndirme yok")?;
        let (url, name, hash, mut tmp, stop, lease) = {
            let s = self.state.lock().unwrap();
            ensure!(
                !s.offline && s.visible && msg["confirm"] == true,
                "Yerel onay gerekli"
            );
            let mut q = self.web.lock().unwrap();
            let j = q.items.get_mut(&id).context("İndirme yok")?;
            ensure!(
                j.status != "done" && !j.lease.is_cancelled(),
                "Görev kapalı"
            );
            let tmp = match j.partial.take() {
                Some(t) => t,
                None => NamedTempFile::new_in(&self.home)?,
            };
            j.stop = CancellationToken::new();
            j.status = "running";
            j.error = None;
            (
                j.url.clone(),
                j.name.clone(),
                j.hash,
                tmp,
                j.stop.clone(),
                j.lease.clone(),
            )
        };
        let result = tokio::select! {biased;
            _=lease.cancelled()=>Err(anyhow::anyhow!("İzin iptal edildi")),
            _=stop.cancelled()=>Err(anyhow::anyhow!("Duraklatıldı")),
            result=self.web_fetch(id,url,&mut tmp,hash)=>result
        };
        let mut q = self.web.lock().unwrap();
        let j = q.items.get_mut(&id).context("İptal edildi")?;
        ensure!(!lease.is_cancelled(), "İzin kaldırıldı");
        if let Err(err) = result {
            j.partial = Some(tmp);
            j.status = if stop.is_cancelled() {
                "paused"
            } else {
                "failed"
            };
            j.error = Some(err.to_string());
            return Err(err);
        }
        j.status = "failed";
        ensure!(!stop.is_cancelled(), "Durduruldu");
        self.area("inbox")?;
        tmp.persist_noclobber(self.home.join("inbox").join(name))
            .context("Hedef dolu veya aynı isim var")?;
        j.status = "done";
        j.eta = Some(0);
        Ok(Value::Null)
    }
    async fn web_fetch(
        &self,
        id: u64,
        url: Url,
        tmp: &mut NamedTempFile,
        hash: blake3::Hash,
    ) -> Result<()> {
        let host = url.domain().context("Alan adı gerekli")?;
        let addr = timeout(WAIT, tokio::net::lookup_host((host, 443)))
            .await??
            .find(|a| matches!(a.ip(),std::net::IpAddr::V4(ip) if public(ip)))
            .context("Genel IPv4 gerekli")?;
        if rustls::crypto::CryptoProvider::get_default().is_none() {
            // Reuse the Iroh ring provider, which does not implement post-quantum key exchange.
            #[allow(deprecated)]
            let _ = rustls::crypto::ring::default_provider().install_default();
        }
        let client = reqwest::Client::builder()
            .https_only(true)
            .no_proxy()
            .resolve(host, addr)
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(WAIT)
            .read_timeout(Duration::from_secs(30))
            .build()?;
        let mut done = tmp.as_file().metadata()?.len();
        let mut request = client.get(url).header(header::ACCEPT_ENCODING, "identity");
        if done > 0 {
            request = request.header(header::RANGE, format!("bytes={done}-"));
        }
        let mut response = request.send().await.map_err(|e| e.without_url())?;
        ensure!(
            response.headers().get(header::CONTENT_ENCODING).is_none(),
            "Kodlama desteklenmiyor"
        );
        let length = response.content_length().context("Boyut gerekli")?;
        ensure!(length > 0, "Boş dosya");
        if response.status() == reqwest::StatusCode::OK {
            tmp.as_file().set_len(0)?;
            done = 0;
        } else {
            let end = done.checked_add(length).context("Uzunluk")?;
            ensure!(
                done > 0
                    && response.status() == reqwest::StatusCode::PARTIAL_CONTENT
                    && response
                        .headers()
                        .get(header::CONTENT_RANGE)
                        .and_then(|v| v.to_str().ok())
                        == Some(&format!("bytes {done}-{}/{end}", end - 1)),
                "Yönlendirme veya geçersiz aralık"
            );
        }
        ensure!(
            fs2::available_space(&self.home)? > length,
            "Disk alanı yetersiz"
        );
        tmp.as_file_mut().seek(std::io::SeekFrom::Start(done))?;
        let total = done + length;
        let start = Instant::now();
        let offset = done;
        while let Some(chunk) = response.chunk().await.map_err(|e| e.without_url())? {
            for part in chunk.chunks(65536) {
                ensure!(part.len() as u64 <= total - done, "Uzunluk aşıldı");
                tmp.write_all(part)?;
                done += part.len() as u64;
                let target = Duration::from_secs_f64((done - offset) as f64 / 4194304.);
                sleep(target.saturating_sub(start.elapsed())).await;
                let mut q = self.web.lock().unwrap();
                let j = q.items.get_mut(&id).context("İptal")?;
                j.total = total;
                j.done = done;
                j.eta = Some(
                    ((total - done) as f64 * start.elapsed().as_secs_f64() / (done - offset) as f64)
                        .ceil() as u64,
                );
            }
        }
        ensure!(done == total, "Eksik içerik");
        tmp.as_file().sync_all()?;
        let mut check = tmp.reopen()?;
        let mut digest = blake3::Hasher::new();
        let mut block = vec![0; 65536];
        loop {
            let n = check.read(&mut block)?;
            if n == 0 {
                break;
            }
            digest.update(&block[..n]);
            tokio::task::yield_now().await;
        }
        if digest.finalize() != hash {
            tmp.as_file().set_len(0)?;
            bail!("BLAKE3 uyuşmadı")
        }
        Ok(())
    }
}

#[test]
fn web_policy() -> Result<()> {
    for url in [
        "http://example.org",
        "https://127.0.0.1",
        "https://[::1]/",
        "https://u@example.org",
        "https://example.org:444",
        "https://h.local/",
    ] {
        assert!(parse(url).is_err())
    }
    for ip in [
        "127.0.0.1",
        "100.64.0.1",
        "10.1.1.2",
        "169.254.169.254",
        "203.0.113.1",
        "224.0.0.1",
    ] {
        assert!(!public(ip.parse()?))
    }
    let mut q = Intake::default();
    let id = iroh::SecretKey::generate().public();
    let token = CancellationToken::new();
    let mut req = json!({"name":"../file","url":"https://example.org/file","hash":blake3::hash(b"fixture").to_hex().to_string()});
    assert!(q.add(id, token.clone(), &req).is_err());
    req["name"] = json!("file");
    for _ in 0..4 {
        q.add(id, token.clone(), &req)?;
    }
    assert!(q.add(id, token.clone(), &req).is_err());
    assert_eq!(q.report()[0]["status"], "pending");
    token.cancel();
    assert_eq!(q.report(), json!([]));
    Ok(())
}

#[cfg(test)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn offer_requires_grant_and_confirmation() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let a = super::tests::device(tmp.path().join("a")).await?;
    let b = super::tests::device(tmp.path().join("b")).await?;
    a.remember(b.id)?;
    b.remember(a.id)?;
    a.hint(b.id, b.address());
    let offer = json!({"op":"webOffer","peer":b.id.to_string(),"url":"https://example.org/test","name":"test","hash":blake3::hash(b"test").to_hex().to_string(),"confirm":true});
    assert!(a.command(offer.clone()).await.is_err());
    let mut grant = json!({"op":"permission","peer":a.id.to_string(),"kind":"web","enabled":true});
    b.command(grant.clone()).await?;
    a.command(offer).await?;
    assert_eq!(
        b.command(json!({"op":"webList"})).await?[0]["status"],
        "pending"
    );
    assert!(
        a.trusted(b.id, json!({"op":"webRun","id":1,"confirm":true}), WAIT)
            .await
            .is_err()
    );
    assert!(b.command(json!({"op":"webRun","id":1})).await.is_err());
    grant["enabled"] = json!(false);
    b.command(grant).await?;
    assert_eq!(b.command(json!({"op":"webList"})).await?, json!([]));
    for n in [a, b] {
        n.endpoint().close().await;
        n.store.shutdown().await?;
    }
    Ok(())
}
