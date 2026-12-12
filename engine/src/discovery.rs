//! Multicast hints never confer trust or online status.
use crate::app::Node;
use anyhow::{Context, Result};
use iroh::EndpointId;
use socket2::{Domain, Socket, Type};
use std::{
    net::{Ipv4Addr, SocketAddr, SocketAddrV4},
    sync::Arc,
    time::Duration,
};
use tokio::net::UdpSocket;
const GROUP: Ipv4Addr = Ipv4Addr::new(239, 255, 73, 41);
const PORT: u16 = 43741;

pub fn address() -> Result<Ipv4Addr> {
    if_addrs::get_if_addrs()?
        .into_iter()
        .find_map(|i| match i.ip() {
            std::net::IpAddr::V4(v) if v.is_private() => Some(v),
            _ => None,
        })
        .context("Özel IPv4 ağı yok")
}
fn now() -> u64 {
    std::time::UNIX_EPOCH
        .elapsed()
        .unwrap_or_default()
        .as_secs()
}
pub fn sign(key: &iroh::SecretKey, addr: SocketAddrV4) -> String {
    let body = format!("TSC3 {} {} {}", key.public(), addr, now());
    format!(
        "{} {}",
        body,
        data_encoding::BASE64URL_NOPAD.encode(&key.sign(body.as_bytes()).to_bytes())
    )
}
fn verify(msg: &str, src: Ipv4Addr) -> Option<(EndpointId, SocketAddrV4)> {
    let (body, sig) = msg.rsplit_once(' ')?;
    let mut fields = body.strip_prefix("TSC3 ")?.split(' ');
    let id = fields.next()?.parse::<EndpointId>().ok()?;
    let addr = fields.next()?.parse::<SocketAddrV4>().ok()?;
    if *addr.ip() != src
        || addr.port() == 0
        || now().abs_diff(fields.next()?.parse().ok()?) > 30
        || fields.next().is_some()
    {
        return None;
    }
    let bytes = data_encoding::BASE64URL_NOPAD.decode(sig.as_bytes()).ok()?;
    id.verify(
        body.as_bytes(),
        &iroh::Signature::from_bytes(&bytes.try_into().ok()?),
    )
    .ok()?;
    Some((id, addr))
}

pub async fn run(node: Arc<Node>) -> Result<()> {
    let ip = *node.address().ip();
    let socket = Socket::new(Domain::IPV4, Type::DGRAM, None)?;
    socket.set_reuse_address(true)?;
    socket.bind(&SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, PORT).into())?;
    socket.join_multicast_v4(&GROUP, &ip)?;
    socket.set_multicast_if_v4(&ip)?;
    socket.set_multicast_ttl_v4(1)?;
    socket.set_nonblocking(true)?;
    let socket = UdpSocket::from_std(socket.into())?;

    let mut tick = tokio::time::interval(Duration::from_secs(10));
    let mut buf = [0; 256];
    loop {
        tokio::select! {
            _=tick.tick()=>{if !node.announcing(){return Ok(());}socket.send_to(node.beacon().as_bytes(),SocketAddrV4::new(GROUP,PORT)).await?;}
            received=socket.recv_from(&mut buf)=>{
                let (n,source)=received?;
                let SocketAddr::V4(source)=source else {continue};
                if !source.ip().is_private() || n>=buf.len(){continue;}
                let Ok(s)=std::str::from_utf8(&buf[..n]) else {continue};
                if let Some((id,addr))=verify(s,*source.ip())
                    && id!=node.id{node.hint(id,addr);}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signed_source() {
        let key = iroh::SecretKey::generate();
        let addr = "192.168.1.8:8080".parse().unwrap();
        let msg = sign(&key, addr);
        assert_eq!(verify(&msg, *addr.ip()), Some((key.public(), addr)));
        assert!(verify(&msg.replace(":8080", ":9090"), *addr.ip()).is_none());
        assert!(verify(&msg, Ipv4Addr::LOCALHOST).is_none());
    }
}
