//! WebRTC data channels for scripts. Each `RTCPeerConnection` is one task with
//! its own UDP socket; `str0m` does ICE, DTLS and SCTP. No audio or video; TURN
//! over TCP only (see `turn`).
//!
//! Orders and news are JSON objects, with message bytes beside them.

use std::collections::{BTreeMap, VecDeque};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use str0m::change::{SdpAnswer, SdpOffer, SdpPendingOffer};
use str0m::channel::{ChannelConfig, ChannelId, Reliability};
use str0m::config::DtlsCert;
use str0m::net::{Protocol, Receive};
use str0m::{Candidate, Event, IceConnectionState, Input, Output, Rtc};
use tokio::net::UdpSocket;
use tokio::sync::mpsc::UnboundedReceiver;

use crate::turn::{self, Relay};

/// An order of the page.
pub struct Order {
    pub command: Value,
    /// The message of a `send`.
    pub data: Vec<u8>,
}

impl Order {
    pub fn parse(command: &str, data: Vec<u8>) -> Option<Self> {
        Some(Self { command: serde_json::from_str(command).ok()?, data })
    }

    /// The first order of a connection.
    pub fn creates(&self) -> bool {
        self.command["op"] == "create"
    }
}

/// Numbers of channels opened by the other side start here.
const REMOTE_CHANNELS: u64 = 1_000_000;
/// How long STUN servers get to answer.
const STUN_WAIT: Duration = Duration::from_millis(1500);
/// How long a TURN server has to give a relay, through Tor if need be.
const TURN_WAIT: Duration = Duration::from_secs(30);
/// How long a connection may take once both descriptions are known.
const CONNECT_WAIT: Duration = Duration::from_secs(30);

/// Runs a connection until the page closes it or drops the sender of `orders`.
///
/// With a `proxy` nothing may leave past it, and UDP would: only the relay is
/// used, as under `iceTransportPolicy: "relay"`. Without a relay such a
/// connection fails instead of showing the device's address.
pub async fn run(mut orders: UnboundedReceiver<Order>, proxy: Option<String>, emit: impl Fn(Value, Vec<u8>)) {
    let Some(first) = orders.recv().await else { return };
    let servers: Vec<IceServer> = serde_json::from_value(first.command["iceServers"].clone()).unwrap_or_default();
    let relay_only = proxy.is_some() || first.command["policy"] == "relay";
    let mut peer = match Peer::new(&servers, relay_only, proxy.as_deref(), &emit).await {
        Ok(peer) => peer,
        Err(error) => {
            emit(json!({"ev": "failed", "message": error}), Vec::new());
            return;
        }
    };
    let mut buffer = vec![0; 65536];
    loop {
        peer.flush(&emit);
        // Renewed by sending, and ICE keeps sending.
        for address in std::mem::take(&mut peer.unpermitted) {
            if let Some(relay) = peer.relay.as_mut() {
                relay.permit(address).await;
            }
        }
        let Some(timeout) = peer.drain(&emit).await else { break };
        tokio::select! {
            order = orders.recv() => match order {
                Some(order) => {
                    if !peer.order(order, &emit) {
                        break;
                    }
                }
                None => break,
            },
            received = receive(peer.socket.as_ref(), &mut buffer) => {
                // An error here is an ICMP "unreachable" for a candidate that did not work.
                if let Ok((length, source)) = received
                    && let Ok(packet) = Receive::new(Protocol::Udp, source, peer.local, &buffer[..length])
                {
                    peer.input(Input::Receive(Instant::now(), packet), &emit);
                }
            }
            message = relayed(peer.relay.as_mut()) => match message {
                Some(message) => {
                    if let Some(relay) = peer.relay.as_mut()
                        && let Some((source, data)) = relay.datagram(&message)
                        && let Ok(packet) = Receive::new(Protocol::Udp, source, relay.address, &data)
                    {
                        peer.input(Input::Receive(Instant::now(), packet), &emit);
                    }
                }
                None => peer.relay = None,
            },
            () = tokio::time::sleep_until(timeout.into()) => {
                peer.input(Input::Timeout(Instant::now()), &emit);
                if peer.too_late() {
                    emit(json!({"ev": "failed", "message": "no route to the other side"}), Vec::new());
                    break;
                }
            }
        }
    }
    peer.shut(&emit).await;
}

#[derive(serde::Deserialize, Default)]
struct IceServer {
    url: String,
    #[serde(default)]
    username: String,
    #[serde(default)]
    credential: String,
}

/// Waits forever without a socket or a relay, to sit in `select!`.
async fn receive(socket: Option<&UdpSocket>, buffer: &mut [u8]) -> std::io::Result<(usize, SocketAddr)> {
    match socket {
        Some(socket) => socket.recv_from(buffer).await,
        None => std::future::pending().await,
    }
}

async fn relayed(relay: Option<&mut Relay>) -> Option<Vec<u8>> {
    match relay {
        Some(relay) => relay.receive().await,
        None => std::future::pending().await,
    }
}

/// The addresses of the candidates a description carries.
fn addresses_in(sdp: &str) -> Vec<SocketAddr> {
    sdp.lines()
        .filter_map(|line| line.trim().strip_prefix("a="))
        .filter(|line| line.starts_with("candidate:"))
        .filter_map(|line| Candidate::from_sdp_string(line).ok())
        .map(|candidate| candidate.addr())
        .collect()
}

/// A relay from the first server that gives one.
async fn allocate(servers: &[IceServer], proxy: Option<&str>, emit: &impl Fn(Value, Vec<u8>)) -> Option<Relay> {
    for server in servers.iter().take(8) {
        let Some((host, port)) = turn::server(&server.url) else { continue };
        let asked = Relay::allocate(&host, port, &server.username, &server.credential, proxy);
        let error = match tokio::time::timeout(TURN_WAIT, asked).await {
            Ok(Ok(relay)) => return Some(relay),
            Ok(Err(error)) => error,
            Err(_) => "no answer".to_owned(),
        };
        emit(json!({"ev": "log", "message": format!("TURN {host}:{port}: {error}")}), Vec::new());
    }
    None
}

#[derive(Default)]
struct Outbox {
    id: Option<ChannelId>,
    queue: VecDeque<(bool, Vec<u8>)>,
}

struct Peer {
    rtc: Rtc,
    /// None when only the relay may be used.
    socket: Option<UdpSocket>,
    relay: Option<Relay>,
    /// Addresses of the other side the relay has yet to be told of.
    unpermitted: Vec<SocketAddr>,
    /// Whether packets last went through the relay.
    through_relay: bool,
    /// The address of the host candidate.
    local: SocketAddr,
    /// What the other side sees, when a STUN server told.
    public: Option<SocketAddr>,
    candidates: Vec<String>,
    channels: BTreeMap<u64, Outbox>,
    /// Channels asked for before the first offer.
    waiting: Vec<(u64, ChannelConfig)>,
    pending: Option<SdpPendingOffer>,
    /// The local description, once made.
    offer: Option<String>,
    remote_channels: u64,
    /// Where packets last went.
    remote: Option<SocketAddr>,
    /// When both descriptions were known.
    started: Option<Instant>,
    connected: bool,
    /// The other side said goodbye.
    closed: bool,
    sent: u64,
    received: u64,
}

fn certificate() -> Result<DtlsCert, rcgen::Error> {
    let key = rcgen::KeyPair::generate_for(&rcgen::PKCS_ECDSA_P256_SHA256)?;
    let certificate = rcgen::CertificateParams::new(vec!["WebRTC".to_owned()])?.self_signed(&key)?;
    Ok(DtlsCert { certificate: certificate.der().to_vec(), private_key: key.serialize_der() })
}

/// The address this device uses to reach the internet. Nothing is sent. Listing
/// the interfaces is not allowed under proot on Android.
async fn local_ip() -> IpAddr {
    for target in ["8.8.8.8:80", "192.168.1.1:80", "10.0.0.1:80"] {
        if let Ok(socket) = UdpSocket::bind("0.0.0.0:0").await
            && socket.connect(target).await.is_ok()
            && let Ok(address) = socket.local_addr()
            && !address.ip().is_unspecified()
        {
            return address.ip();
        }
    }
    IpAddr::V4(Ipv4Addr::LOCALHOST)
}

/// `stun:host:port` to `host:port`.
fn stun_server(url: &str) -> Option<String> {
    let rest = url.strip_prefix("stun:")?.split('?').next()?;
    Some(if rest.contains(':') { rest.to_owned() } else { format!("{rest}:3478") })
}

const MAGIC: [u8; 4] = [0x21, 0x12, 0xa4, 0x42];

/// The address in a STUN binding answer.
fn mapped_address(packet: &[u8], transaction: &[u8]) -> Option<SocketAddr> {
    if packet.len() < 20 || packet[..2] != [1, 1] || &packet[8..20] != transaction {
        return None;
    }
    let mut rest = &packet[20..];
    while rest.len() >= 4 {
        let kind = u16::from_be_bytes([rest[0], rest[1]]);
        let length = usize::from(u16::from_be_bytes([rest[2], rest[3]]));
        let value = rest.get(4..4 + length)?;
        // XOR-MAPPED-ADDRESS, IPv4.
        if kind == 0x20 && length >= 8 && value[1] == 1 {
            let port = u16::from_be_bytes([value[2], value[3]]) ^ 0x2112;
            let ip = Ipv4Addr::new(value[4] ^ MAGIC[0], value[5] ^ MAGIC[1], value[6] ^ MAGIC[2], value[7] ^ MAGIC[3]);
            return Some(SocketAddr::new(ip.into(), port));
        }
        rest = rest.get(4 + length.next_multiple_of(4)..)?;
    }
    None
}

/// Asks all the STUN servers at once; the first answer wins.
async fn public_address(socket: &UdpSocket, servers: &[String]) -> Option<SocketAddr> {
    let mut transaction = [0; 12];
    ring::rand::SecureRandom::fill(&ring::rand::SystemRandom::new(), &mut transaction).ok()?;
    let mut request = vec![0, 1, 0, 0];
    request.extend_from_slice(&MAGIC);
    request.extend_from_slice(&transaction);
    let ask = async {
        let mut asked = false;
        for server in servers.iter().filter_map(|url| stun_server(url)).take(4) {
            let Ok(mut addresses) = tokio::net::lookup_host(server).await else { continue };
            if let Some(address) = addresses.find(SocketAddr::is_ipv4) {
                asked |= socket.send_to(&request, address).await.is_ok();
            }
        }
        if !asked {
            return None;
        }
        let mut buffer = [0; 1024];
        loop {
            if let Ok((length, _)) = socket.recv_from(&mut buffer).await
                && let Some(address) = mapped_address(&buffer[..length], &transaction)
            {
                return Some(address);
            }
        }
    };
    tokio::time::timeout(STUN_WAIT, ask).await.ok().flatten()
}

fn config_of(command: &Value) -> ChannelConfig {
    let number = |name: &str| command[name].as_u64().map(|n| n.min(65535) as u16);
    ChannelConfig {
        label: command["label"].as_str().unwrap_or("").to_owned(),
        ordered: command["ordered"].as_bool().unwrap_or(true),
        reliability: match (number("maxRetransmits"), number("maxPacketLifeTime")) {
            (Some(retransmits), _) => Reliability::MaxRetransmits { retransmits },
            (None, Some(lifetime)) => Reliability::MaxPacketLifetime { lifetime },
            (None, None) => Reliability::Reliable,
        },
        negotiated: number("negotiated"),
        protocol: command["protocol"].as_str().unwrap_or("").to_owned(),
    }
}

impl Peer {
    async fn new(
        servers: &[IceServer],
        relay_only: bool,
        proxy: Option<&str>,
        emit: &impl Fn(Value, Vec<u8>),
    ) -> Result<Self, String> {
        let certificate = certificate().map_err(|e| e.to_string())?;
        let mut rtc = Rtc::builder()
            .set_crypto_provider(Arc::new(str0m_rust_crypto::default_provider()))
            .set_dtls_cert(certificate)
            .build(Instant::now());
        let mut candidates = Vec::new();
        let (mut socket, mut public) = (None, None);
        let mut local = SocketAddr::new(Ipv4Addr::UNSPECIFIED.into(), 0);
        if !relay_only {
            let bound = UdpSocket::bind("0.0.0.0:0").await.map_err(|e| e.to_string())?;
            let port = bound.local_addr().map_err(|e| e.to_string())?.port();
            local = SocketAddr::new(local_ip().await, port);
            let stun: Vec<String> = servers.iter().map(|s| s.url.clone()).collect();
            public = public_address(&bound, &stun).await;
            socket = Some(bound);
            let host = Candidate::host(local, "udp").map_err(|e| e.to_string())?;
            if let Some(added) = rtc.add_local_candidate(host) {
                candidates.push(added.to_sdp_string());
            }
            if let Some(public) = public
                && public != local
                && let Ok(candidate) = Candidate::server_reflexive(public, local, "udp")
                && let Some(added) = rtc.add_local_candidate(candidate)
            {
                candidates.push(added.to_sdp_string());
            }
        }
        let relay = allocate(servers, proxy, emit).await;
        if let Some(relay) = &relay
            && let Ok(candidate) = Candidate::relayed(relay.address, relay.address, "udp")
            && let Some(added) = rtc.add_local_candidate(candidate)
        {
            candidates.push(added.to_sdp_string());
        }
        Ok(Self {
            rtc,
            socket,
            relay,
            through_relay: false,
            unpermitted: Vec::new(),
            local,
            public,
            candidates,
            channels: BTreeMap::new(),
            waiting: Vec::new(),
            pending: None,
            offer: None,
            remote_channels: REMOTE_CHANNELS,
            remote: None,
            started: None,
            connected: false,
            closed: false,
            sent: 0,
            received: 0,
        })
    }

    /// Sends a packet the way its source address says.
    async fn transmit(&mut self, source: SocketAddr, destination: SocketAddr, data: &[u8]) {
        self.through_relay = self.relay.as_ref().is_some_and(|r| r.address == source);
        match (&mut self.relay, &self.socket) {
            (Some(relay), _) if self.through_relay => relay.send(destination, data).await,
            (_, Some(socket)) => {
                let _ = socket.send_to(data, destination).await;
            }
            _ => {}
        }
    }

    fn too_late(&self) -> bool {
        !self.connected && self.started.is_some_and(|at| at.elapsed() > CONNECT_WAIT)
    }

    fn description(&self, token: &Value, kind: &str, sdp: &str) -> Value {
        json!({"ev": "sdp", "token": token, "type": kind, "sdp": sdp, "candidates": self.candidates})
    }

    fn open_channel(&mut self, number: u64, config: ChannelConfig) {
        let id = self.rtc.direct_api().create_data_channel(config);
        self.channels.entry(number).or_default().id = Some(id);
    }

    /// Carries out one order; `false` ends the connection.
    fn order(&mut self, order: Order, emit: &impl Fn(Value, Vec<u8>)) -> bool {
        let command = order.command;
        let token = command["token"].clone();
        let fail = |message: String| emit(json!({"ev": "error", "token": token, "message": message}), Vec::new());
        match command["op"].as_str().unwrap_or("") {
            "channel" => {
                let number = command["ch"].as_u64().unwrap_or(0);
                let config = config_of(&command);
                self.channels.entry(number).or_default();
                if self.offer.is_none() && self.started.is_none() {
                    self.waiting.push((number, config));
                } else {
                    self.open_channel(number, config);
                }
            }
            "offer" => {
                if self.pending.is_none() {
                    let mut change = self.rtc.sdp_api();
                    for (number, config) in self.waiting.drain(..) {
                        self.channels.entry(number).or_default().id = Some(change.add_channel_with_config(config));
                    }
                    match change.apply() {
                        Some((offer, pending)) => {
                            self.pending = Some(pending);
                            self.offer = Some(offer.to_sdp_string());
                        }
                        None if self.offer.is_some() => {}
                        None => {
                            fail("an offer needs a data channel; audio and video are not supported".to_owned());
                            return true;
                        }
                    }
                }
                let sdp = self.offer.clone().unwrap_or_default();
                emit(self.description(&command["token"], "offer", &sdp), Vec::new());
            }
            "answer" => {
                self.unpermitted.extend(addresses_in(command["sdp"].as_str().unwrap_or("")));
                // Taking the other side's offer drops ours, if both offered.
                self.pending = None;
                let answer: Result<SdpAnswer, String> = SdpOffer::from_sdp_string(command["sdp"].as_str().unwrap_or(""))
                    .map_err(|e| e.to_string())
                    .and_then(|offer| self.rtc.sdp_api().accept_offer(offer).map_err(|e| e.to_string()));
                match answer {
                    Ok(answer) => {
                        let sdp = answer.to_sdp_string();
                        self.offer = Some(sdp.clone());
                        self.started = Some(Instant::now());
                        for (number, config) in std::mem::take(&mut self.waiting) {
                            self.open_channel(number, config);
                        }
                        emit(self.description(&command["token"], "answer", &sdp), Vec::new());
                    }
                    Err(error) => fail(error),
                }
            }
            "accept" => {
                self.unpermitted.extend(addresses_in(command["sdp"].as_str().unwrap_or("")));
                let Some(pending) = self.pending.take() else {
                    fail("no offer is waiting for an answer".to_owned());
                    return true;
                };
                let accepted = SdpAnswer::from_sdp_string(command["sdp"].as_str().unwrap_or(""))
                    .map_err(|e| e.to_string())
                    .and_then(|answer| self.rtc.sdp_api().accept_answer(pending, answer).map_err(|e| e.to_string()));
                match accepted {
                    Ok(()) => {
                        self.started = Some(Instant::now());
                        emit(json!({"ev": "ok", "token": token}), Vec::new());
                    }
                    Err(error) => fail(error),
                }
            }
            "rollback" => {
                self.pending = None;
            }
            "candidate" => {
                // Names ending in .local hide addresses; those are learnt from the packets.
                if let Ok(candidate) = Candidate::from_sdp_string(command["candidate"].as_str().unwrap_or("")) {
                    self.unpermitted.push(candidate.addr());
                    self.rtc.add_remote_candidate(candidate);
                }
            }
            "send" => {
                if let Some(outbox) = command["ch"].as_u64().and_then(|n| self.channels.get_mut(&n)) {
                    outbox.queue.push_back((command["binary"].as_bool().unwrap_or(false), order.data));
                }
            }
            "closeChannel" => {
                let number = command["ch"].as_u64().unwrap_or(0);
                self.waiting.retain(|(n, _)| *n != number);
                if let Some(id) = self.channels.remove(&number).and_then(|outbox| outbox.id) {
                    self.rtc.direct_api().close_data_channel(id);
                }
                emit(json!({"ev": "closed", "ch": number}), Vec::new());
            }
            "close" => return false,
            _ => {}
        }
        true
    }

    /// Hands queued messages to SCTP as far as its buffer takes them.
    fn flush(&mut self, emit: &impl Fn(Value, Vec<u8>)) {
        if !self.connected {
            return;
        }
        for (number, outbox) in &mut self.channels {
            let Some(mut channel) = outbox.id.and_then(|id| self.rtc.channel(id)) else { continue };
            let mut bytes = 0;
            while let Some((binary, data)) = outbox.queue.front() {
                match channel.write(*binary, data) {
                    Ok(true) => {
                        bytes += data.len();
                        outbox.queue.pop_front();
                    }
                    Ok(false) => break,
                    Err(_) => {
                        outbox.queue.pop_front();
                    }
                }
            }
            if bytes > 0 {
                self.sent += bytes as u64;
                emit(json!({"ev": "sent", "ch": number, "bytes": bytes}), Vec::new());
            }
        }
    }

    /// Sends what is ready and reports what happened; the next timeout, or
    /// `None` when the connection is over.
    async fn drain(&mut self, emit: &impl Fn(Value, Vec<u8>)) -> Option<Instant> {
        loop {
            if !self.rtc.is_alive() || self.closed {
                return None;
            }
            match self.rtc.poll_output() {
                Ok(Output::Timeout(at)) => return Some(at),
                Ok(Output::Transmit(packet)) => {
                    self.remote = Some(packet.destination);
                    self.transmit(packet.source, packet.destination, &packet.contents).await;
                }
                Ok(Output::Event(event)) => self.event(event, emit),
                Err(error) => {
                    emit(json!({"ev": "failed", "message": error.to_string()}), Vec::new());
                    return None;
                }
            }
        }
    }

    fn input(&mut self, input: Input, emit: &impl Fn(Value, Vec<u8>)) {
        if self.rtc.accepts(&input)
            && let Err(error) = self.rtc.handle_input(input)
        {
            emit(json!({"ev": "log", "message": error.to_string()}), Vec::new());
        }
    }

    fn number_of(&self, id: ChannelId) -> Option<u64> {
        self.channels.iter().find(|(_, outbox)| outbox.id == Some(id)).map(|(number, _)| *number)
    }

    fn event(&mut self, event: Event, emit: &impl Fn(Value, Vec<u8>)) {
        match event {
            Event::Closed => self.closed = true,
            Event::Connected => {
                self.connected = true;
                let kind = |address: Option<SocketAddr>| match address {
                    Some(address) if address.ip() == self.local.ip() => "host",
                    Some(_) if self.public.is_some() => "srflx",
                    _ => "host",
                };
                let (local, local_type) = match &self.relay {
                    Some(relay) if self.through_relay => (relay.address.ip(), "relay"),
                    _ => (self.local.ip(), kind(Some(self.local))),
                };
                emit(
                    json!({"ev": "connected",
                           "local": local.to_string(), "localType": local_type,
                           "remote": self.remote.map(|a| a.ip().to_string()).unwrap_or_default()}),
                    Vec::new(),
                );
            }
            Event::IceConnectionStateChange(state) => {
                let state = match state {
                    IceConnectionState::New => "new",
                    IceConnectionState::Checking => "checking",
                    IceConnectionState::Connected => "connected",
                    IceConnectionState::Completed => "completed",
                    IceConnectionState::Disconnected => "disconnected",
                };
                emit(json!({"ev": "ice", "state": state}), Vec::new());
            }
            Event::ChannelOpen(id, label) => {
                let (number, remote) = match self.number_of(id) {
                    Some(number) => (number, false),
                    None => {
                        let number = self.remote_channels;
                        self.remote_channels += 1;
                        self.channels.entry(number).or_default().id = Some(id);
                        (number, true)
                    }
                };
                let (ordered, protocol) = self
                    .rtc
                    .channel(id)
                    .and_then(|c| c.config().map(|c| (c.ordered, c.protocol.clone())))
                    .unwrap_or((true, String::new()));
                let stream = self.rtc.direct_api().sctp_stream_id_by_channel_id(id);
                emit(
                    json!({"ev": "open", "ch": number, "remote": remote, "label": label,
                           "ordered": ordered, "protocol": protocol, "id": stream}),
                    Vec::new(),
                );
            }
            Event::ChannelData(message) => {
                if let Some(number) = self.number_of(message.id) {
                    self.received += message.data.len() as u64;
                    emit(json!({"ev": "message", "ch": number, "binary": message.binary}), message.data);
                }
            }
            Event::ChannelClose(id) => {
                if let Some(number) = self.number_of(id) {
                    self.channels.remove(&number);
                    emit(json!({"ev": "closed", "ch": number}), Vec::new());
                }
            }
            _ => {}
        }
    }

    /// Tells the other side and the page that this is over.
    async fn shut(&mut self, emit: &impl Fn(Value, Vec<u8>)) {
        if self.rtc.is_alive() {
            let _ = self.rtc.close();
            // Events may come between the packets that say goodbye.
            for _ in 0..256 {
                match self.rtc.poll_output() {
                    Ok(Output::Transmit(packet)) => {
                        self.transmit(packet.source, packet.destination, &packet.contents).await;
                    }
                    Ok(Output::Event(_)) => {}
                    Ok(Output::Timeout(_)) | Err(_) => break,
                }
            }
        }
        if let Some(relay) = &mut self.relay {
            relay.release().await;
        }
        emit(json!({"ev": "shut"}), Vec::new());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stun_answer_and_server_address() {
        let transaction = [7; 12];
        let mut packet = vec![1, 1, 0, 12];
        packet.extend_from_slice(&MAGIC);
        packet.extend_from_slice(&transaction);
        // 1.2.3.4:5000
        packet.extend_from_slice(&[0, 0x20, 0, 8, 0, 1, 0x13 ^ 0x21, 0x88 ^ 0x12]);
        packet.extend_from_slice(&[1 ^ 0x21, 2 ^ 0x12, 3 ^ 0xa4, 4 ^ 0x42]);
        assert_eq!(mapped_address(&packet, &transaction), Some("1.2.3.4:5000".parse().unwrap()));
        assert_eq!(mapped_address(&packet, &[0; 12]), None);
        assert_eq!(stun_server("stun:a.test").as_deref(), Some("a.test:3478"));
        assert_eq!(stun_server("turn:a.test:1"), None);
    }

    /// Two connections of ours talk through the loopback or local network.
    #[tokio::test(flavor = "multi_thread")]
    async fn two_peers_exchange_messages() {
        use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

        type News = UnboundedReceiver<(Value, Vec<u8>)>;
        fn start() -> (UnboundedSender<Order>, News) {
            let (orders, receiver) = unbounded_channel();
            let (sender, news) = unbounded_channel();
            tokio::spawn(run(receiver, None, move |event, data| {
                let _ = sender.send((event, data));
            }));
            (orders, news)
        }
        async fn wait(news: &mut News, ev: &str) -> (Value, Vec<u8>) {
            loop {
                let next = tokio::time::timeout(Duration::from_secs(10), news.recv()).await;
                let (event, data) = next.unwrap_or_else(|_| panic!("no {ev}")).expect("ended");
                assert!(event["ev"] != "failed" && event["ev"] != "error", "{event}");
                if event["ev"] == ev {
                    return (event, data);
                }
            }
        }
        fn order(to: &UnboundedSender<Order>, command: Value, data: &[u8]) {
            assert!(to.send(Order { command, data: data.to_vec() }).is_ok());
        }

        let (a, mut a_news) = start();
        let (b, mut b_news) = start();
        order(&a, json!({"op": "create"}), &[]);
        order(&b, json!({"op": "create"}), &[]);
        order(&a, json!({"op": "channel", "ch": 1, "label": "data"}), &[]);
        order(&a, json!({"op": "offer", "token": 1}), &[]);
        let offer = wait(&mut a_news, "sdp").await.0;
        order(&b, json!({"op": "answer", "token": 2, "sdp": offer["sdp"]}), &[]);
        let answer = wait(&mut b_news, "sdp").await.0;
        order(&a, json!({"op": "accept", "sdp": answer["sdp"]}), &[]);

        let opened = wait(&mut b_news, "open").await.0;
        assert_eq!(opened["label"], "data");
        assert_eq!(opened["remote"], true);
        wait(&mut a_news, "open").await;

        // More than fits in the SCTP buffer at once, so the queue has to work.
        let big = vec![5u8; 16 * 1024];
        for _ in 0..64 {
            order(&a, json!({"op": "send", "ch": 1, "binary": true}), &big);
        }
        for _ in 0..64 {
            assert_eq!(wait(&mut b_news, "message").await.1, big);
        }
        order(&b, json!({"op": "send", "ch": opened["ch"], "binary": false}), "ñandú".as_bytes());
        assert_eq!(wait(&mut a_news, "message").await.1, "ñandú".as_bytes());

        // The other side learns of it at once, not by missing replies.
        order(&a, json!({"op": "closeChannel", "ch": 1}), &[]);
        order(&a, json!({"op": "close"}), &[]);
        wait(&mut a_news, "shut").await;
        wait(&mut b_news, "shut").await;
    }
}
