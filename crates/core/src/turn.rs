//! A TURN client (RFC 5766) over TCP, which a SOCKS proxy can carry. The relay
//! gets one UDP address on the server; datagrams to and from it travel in
//! STUN indications inside the connection.

use std::collections::BTreeMap;
use std::net::{IpAddr, SocketAddr};
use std::time::{Duration, Instant};

use md5::{Digest, Md5};
use ring::hmac;
use ring::rand::SecureRandom;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::net::tcp::OwnedWriteHalf;
use tokio::sync::mpsc::{Receiver, channel};

const MAGIC: [u8; 4] = [0x21, 0x12, 0xa4, 0x42];

const ALLOCATE: u16 = 0x003;
const REFRESH: u16 = 0x004;
const SEND: u16 = 0x006;
const DATA_METHOD: u16 = 0x007;
const PERMISSION: u16 = 0x008;

const USERNAME: u16 = 0x0006;
const INTEGRITY: u16 = 0x0008;
const ERROR: u16 = 0x0009;
const LIFETIME: u16 = 0x000d;
const PEER: u16 = 0x0012;
const DATA: u16 = 0x0013;
const REALM: u16 = 0x0014;
const NONCE: u16 = 0x0015;
const RELAYED: u16 = 0x0016;
const TRANSPORT: u16 = 0x0019;

/// Allocations last ten minutes and permissions five.
const ALLOCATION: Duration = Duration::from_secs(240);
const PERMITTED: Duration = Duration::from_secs(180);

/// `turn:host:port?transport=tcp`. `None` for STUN, TLS and UDP-only addresses.
pub fn server(url: &str) -> Option<(String, u16)> {
    let rest = url.strip_prefix("turn:")?;
    let (address, query) = rest.split_once('?').unwrap_or((rest, ""));
    if query == "transport=udp" {
        return None;
    }
    let (host, port) = match address.rsplit_once(':') {
        Some((host, port)) => (host, port.parse().ok()?),
        None => (address, 3478),
    };
    Some((host.trim_matches(['[', ']']).to_owned(), port))
}

/// A SOCKS5 CONNECT by name, so that the proxy resolves it.
async fn through(proxy: &str, host: &str, port: u16) -> Result<TcpStream, String> {
    let address = ["socks5h://", "socks5://"]
        .iter()
        .find_map(|scheme| proxy.strip_prefix(scheme))
        .ok_or("only a SOCKS5 proxy can carry TURN")?
        .trim_end_matches('/');
    let fail = |e: std::io::Error| format!("proxy: {e}");
    let mut stream = TcpStream::connect(address).await.map_err(fail)?;
    stream.write_all(&[5, 1, 0]).await.map_err(fail)?;
    let mut hello = [0; 2];
    stream.read_exact(&mut hello).await.map_err(fail)?;
    let length = u8::try_from(host.len()).map_err(|_| "host name too long")?;
    let mut request = vec![5, 1, 0, 3, length];
    request.extend_from_slice(host.as_bytes());
    request.extend_from_slice(&port.to_be_bytes());
    stream.write_all(&request).await.map_err(fail)?;
    let mut head = [0; 4];
    stream.read_exact(&mut head).await.map_err(fail)?;
    if hello != [5, 0] || head[1] != 0 {
        return Err("the proxy refused the connection".to_owned());
    }
    let rest = if head[3] == 4 { 18 } else { 6 };
    stream.read_exact(&mut vec![0; rest]).await.map_err(fail)?;
    Ok(stream)
}

struct Message {
    method: u16,
    /// 0 request, 1 indication, 2 success, 3 error.
    class: u16,
    attributes: Vec<(u16, Vec<u8>)>,
}

impl Message {
    fn get(&self, kind: u16) -> Option<&[u8]> {
        self.attributes.iter().find(|a| a.0 == kind).map(|a| a.1.as_slice())
    }

    fn error(&self) -> u16 {
        match self.get(ERROR) {
            Some([_, _, class, number, ..]) => u16::from(*class & 7) * 100 + u16::from(*number),
            _ => 0,
        }
    }

    fn parse(packet: &[u8]) -> Option<Self> {
        if packet.len() < 20 || packet[4..8] != MAGIC {
            return None;
        }
        let kind = u16::from_be_bytes([packet[0], packet[1]]);
        let method = (kind & 0x000f) | ((kind & 0x00e0) >> 1) | ((kind & 0x3e00) >> 2);
        let class = ((kind >> 4) & 1) | ((kind >> 7) & 2);
        let mut attributes = Vec::new();
        let mut rest = &packet[20..];
        while rest.len() >= 4 {
            let kind = u16::from_be_bytes([rest[0], rest[1]]);
            let length = usize::from(u16::from_be_bytes([rest[2], rest[3]]));
            attributes.push((kind, rest.get(4..4 + length)?.to_vec()));
            rest = rest.get(4 + length.next_multiple_of(4)..).unwrap_or_default();
        }
        Some(Self { method, class, attributes })
    }
}

/// An IPv4 address the way STUN hides it.
fn xor_address(address: SocketAddr) -> Option<Vec<u8>> {
    let IpAddr::V4(ip) = address.ip() else { return None };
    let mut value = vec![0, 1];
    value.extend_from_slice(&(address.port() ^ 0x2112).to_be_bytes());
    value.extend(ip.octets().iter().zip(MAGIC).map(|(a, b)| a ^ b));
    Some(value)
}

fn xored(value: &[u8]) -> Option<SocketAddr> {
    let [_, 1, high, low, a, b, c, d] = *value else { return None };
    let ip = [a ^ MAGIC[0], b ^ MAGIC[1], c ^ MAGIC[2], d ^ MAGIC[3]];
    Some(SocketAddr::new(IpAddr::from(ip), u16::from_be_bytes([high, low]) ^ 0x2112))
}

fn attribute(packet: &mut Vec<u8>, kind: u16, value: &[u8]) {
    packet.extend_from_slice(&kind.to_be_bytes());
    packet.extend_from_slice(&(value.len() as u16).to_be_bytes());
    packet.extend_from_slice(value);
    packet.resize(packet.len().next_multiple_of(4), 0);
    let length = (packet.len() - 20) as u16;
    packet[2..4].copy_from_slice(&length.to_be_bytes());
}

#[derive(Default)]
struct Auth {
    username: String,
    credential: String,
    realm: Vec<u8>,
    nonce: Vec<u8>,
}

/// A message; requests are signed once the server has named its realm.
fn message(method: u16, indication: bool, attributes: &[(u16, &[u8])], auth: &Auth) -> Vec<u8> {
    let class: u16 = if indication { 0x0010 } else { 0 };
    let mut packet = (method | class).to_be_bytes().to_vec();
    packet.extend_from_slice(&[0, 0]);
    packet.extend_from_slice(&MAGIC);
    let mut transaction = [0; 12];
    let _ = ring::rand::SystemRandom::new().fill(&mut transaction);
    packet.extend_from_slice(&transaction);
    for (kind, value) in attributes {
        attribute(&mut packet, *kind, value);
    }
    if !indication && !auth.realm.is_empty() {
        attribute(&mut packet, USERNAME, auth.username.as_bytes());
        attribute(&mut packet, REALM, &auth.realm);
        attribute(&mut packet, NONCE, &auth.nonce);
        let mut key = Md5::new();
        key.update(auth.username.as_bytes());
        key.update(b":");
        key.update(&auth.realm);
        key.update(b":");
        key.update(auth.credential.as_bytes());
        let key = hmac::Key::new(hmac::HMAC_SHA1_FOR_LEGACY_USE_ONLY, &key.finalize());
        // The length the digest covers already counts the digest itself.
        let length = (packet.len() - 20 + 24) as u16;
        packet[2..4].copy_from_slice(&length.to_be_bytes());
        let digest = hmac::sign(&key, &packet);
        attribute(&mut packet, INTEGRITY, digest.as_ref());
    }
    packet
}

pub struct Relay {
    /// The address the other side sends to.
    pub address: SocketAddr,
    writer: OwnedWriteHalf,
    incoming: Receiver<Vec<u8>>,
    auth: Auth,
    permitted: BTreeMap<IpAddr, Instant>,
    refreshed: Instant,
}

impl Relay {
    pub async fn allocate(
        host: &str,
        port: u16,
        username: &str,
        credential: &str,
        proxy: Option<&str>,
    ) -> Result<Self, String> {
        let stream = match proxy {
            Some(proxy) => through(proxy, host, port).await?,
            None => TcpStream::connect((host, port)).await.map_err(|e| e.to_string())?,
        };
        let (mut reader, mut writer) = stream.into_split();
        // Read in a task of its own: a cancelled read would lose half a message.
        let (sender, mut incoming) = channel(256);
        tokio::spawn(async move {
            loop {
                let mut packet = vec![0; 20];
                if reader.read_exact(&mut packet).await.is_err() {
                    break;
                }
                let length = usize::from(u16::from_be_bytes([packet[2], packet[3]]));
                packet.resize(20 + length, 0);
                if reader.read_exact(&mut packet[20..]).await.is_err() || sender.send(packet).await.is_err() {
                    break;
                }
            }
        });
        let mut auth = Auth { username: username.to_owned(), credential: credential.to_owned(), ..Auth::default() };
        // UDP between the server and the other side.
        let wanted: &[(u16, &[u8])] = &[(TRANSPORT, &[17, 0, 0, 0])];
        // The first answer is a refusal that says how to sign.
        for _ in 0..3 {
            writer.write_all(&message(ALLOCATE, false, wanted, &auth)).await.map_err(|e| e.to_string())?;
            let packet = incoming.recv().await.ok_or("the server hung up")?;
            let answer = Message::parse(&packet).ok_or("not a TURN server")?;
            if answer.class == 2 {
                let address = answer.get(RELAYED).and_then(xored).ok_or("no relayed address")?;
                let (permitted, refreshed) = (BTreeMap::new(), Instant::now());
                return Ok(Self { address, writer, incoming, auth, permitted, refreshed });
            }
            let (Some(realm), Some(nonce)) = (answer.get(REALM), answer.get(NONCE)) else {
                return Err(format!("refused with error {}", answer.error()));
            };
            if !auth.realm.is_empty() && answer.error() != 438 {
                return Err("wrong user name or password".to_owned());
            }
            (auth.realm, auth.nonce) = (realm.to_vec(), nonce.to_vec());
        }
        Err("the server keeps refusing".to_owned())
    }

    async fn write(&mut self, packet: Vec<u8>) {
        // A lost connection shows as ICE losing the other side.
        let _ = self.writer.write_all(&packet).await;
    }

    /// Lets datagrams of this address in. The server drops those of addresses
    /// never asked for, so this is done as soon as one of them is known.
    pub async fn permit(&mut self, peer: SocketAddr) {
        let Some(address) = xor_address(peer) else { return };
        if self.permitted.get(&peer.ip()).is_none_or(|at| at.elapsed() > PERMITTED) {
            self.permitted.insert(peer.ip(), Instant::now());
            let packet = message(PERMISSION, false, &[(PEER, &address)], &self.auth);
            self.write(packet).await;
        }
    }

    /// Sends one datagram from the relayed address.
    pub async fn send(&mut self, peer: SocketAddr, data: &[u8]) {
        let Some(address) = xor_address(peer) else { return };
        self.permit(peer).await;
        if self.refreshed.elapsed() > ALLOCATION {
            self.refreshed = Instant::now();
            let packet = message(REFRESH, false, &[(LIFETIME, &600u32.to_be_bytes())], &self.auth);
            self.write(packet).await;
        }
        let packet = message(SEND, true, &[(PEER, &address), (DATA, data)], &self.auth);
        self.write(packet).await;
    }

    /// The next message of the server; `None` once the connection is gone.
    /// Safe to cancel.
    pub async fn receive(&mut self) -> Option<Vec<u8>> {
        self.incoming.recv().await
    }

    /// The datagram a message of the server carries, and who sent it.
    pub fn datagram(&mut self, packet: &[u8]) -> Option<(SocketAddr, Vec<u8>)> {
        let message = Message::parse(packet)?;
        if message.class == 3 {
            if message.error() == 438
                && let Some(nonce) = message.get(NONCE)
            {
                // Ask again with the new nonce.
                self.auth.nonce = nonce.to_vec();
                self.permitted.clear();
                self.refreshed = Instant::now() - ALLOCATION;
            }
            return None;
        }
        if message.class != 1 || message.method != DATA_METHOD {
            return None;
        }
        Some((message.get(PEER).and_then(xored)?, message.get(DATA)?.to_vec()))
    }

    /// Gives the allocation back: servers limit how many a user holds.
    pub async fn release(&mut self) {
        let packet = message(REFRESH, false, &[(LIFETIME, &0u32.to_be_bytes())], &self.auth);
        self.write(packet).await;
        let _ = self.writer.shutdown().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_of_servers_and_peers() {
        assert_eq!(server("turn:a.test:1?transport=tcp"), Some(("a.test".to_owned(), 1)));
        assert_eq!(server("turn:a.test"), Some(("a.test".to_owned(), 3478)));
        assert_eq!(server("turn:a.test:3478?transport=udp"), None);
        assert_eq!(server("stun:a.test"), None);
        let address = "192.0.2.7:5000".parse().unwrap();
        assert_eq!(xored(&xor_address(address).unwrap()), Some(address));
    }
}
