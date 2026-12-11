//! Signed, short-lived invitations. Possession alone never grants trust.
use anyhow::{Context, Result, ensure};
use chacha20poly1305::aead::{OsRng, rand_core::RngCore};
use data_encoding::BASE64URL_NOPAD as B64;
use iroh::{EndpointId, SecretKey, Signature};
use std::{
    net::SocketAddrV4,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const LIFE: u64 = 90;
fn now() -> Result<u64> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs())
}

pub struct Invite {
    pub host: EndpointId,
    pub address: SocketAddrV4,
    pub text: String,
    pub deadline: Instant,
}
impl Invite {
    pub fn issue(key: &SecretKey, address: SocketAddrV4) -> Result<Self> {
        let mut nonce = [0u8; 32];
        OsRng
            .try_fill_bytes(&mut nonce)
            .map_err(|_| anyhow::anyhow!("Rastgele veri yok"))?;
        let body = format!(
            "taiga-pair-v1|{}|{}|{}|{}",
            key.public(),
            address,
            now()? + LIFE,
            B64.encode(&nonce)
        );
        let sig = B64.encode(&key.sign(body.as_bytes()).to_bytes());
        Self::parse(&format!("{body}|{sig}"))
    }

    pub fn parse(text: &str) -> Result<Self> {
        ensure!(text.len() <= 384, "Davet çok uzun");
        let (body, sig) = text.rsplit_once('|').context("Davet eksik")?;
        let parts: Vec<_> = body.split('|').collect();
        ensure!(
            parts.len() == 5 && parts[0] == "taiga-pair-v1",
            "Davet sürümü"
        );
        let host: EndpointId = parts[1].parse()?;
        host.verify(
            body.as_bytes(),
            &Signature::from_bytes(
                &B64.decode(sig.as_bytes())?
                    .try_into()
                    .map_err(|_| anyhow::anyhow!("İmza boyutu"))?,
            ),
        )?;
        let address: SocketAddrV4 = parts[2].parse()?;
        ensure!(
            crate::local(*address.ip())
                && address.port() != 0
                && B64.decode(parts[4].as_bytes())?.len() == 32,
            "Adres veya nonce geçersiz"
        );
        let left = parts[3].parse::<u64>()?.saturating_sub(now()?);
        ensure!((1..=LIFE).contains(&left), "Davet süresi geçersiz");
        Ok(Self {
            host,
            address,
            text: text.into(),
            deadline: Instant::now() + Duration::from_secs(left),
        })
    }
}

#[derive(Default)]
pub struct Gate(Option<Invite>);
impl Gate {
    pub fn replace(&mut self, invite: Invite) {
        self.0 = Some(invite);
    }
    pub fn claim(&mut self, text: &str, peer: EndpointId) -> Result<Instant> {
        let active = self.0.as_ref().context("Etkin davet yok")?;
        ensure!(
            active.deadline > Instant::now() && active.text == text && active.host != peer,
            "Davet reddedildi"
        );
        Ok(self.0.take().unwrap().deadline)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tamper_replay_timeout() {
        let key = SecretKey::generate();
        let peer = SecretKey::generate().public();
        let addr = "192.168.1.8:8000".parse().unwrap();
        let mut gate = Gate::default();
        let invite = Invite::issue(&key, addr).unwrap();
        let text = invite.text.clone();
        assert_eq!(invite.address, addr);
        assert!(Invite::parse(&text.replace(":8000", ":8001")).is_err());
        gate.replace(invite);
        assert!(gate.claim(&text, key.public()).is_err());
        assert!(gate.claim(&text, peer).is_ok());
        assert!(gate.claim(&text, peer).is_err());
        let mut expired = Invite::issue(&key, addr).unwrap();
        expired.deadline = Instant::now();
        let text = expired.text.clone();
        gate.replace(expired);
        assert!(gate.claim(&text, peer).is_err());
    }
}
