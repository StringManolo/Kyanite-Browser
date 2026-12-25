//! WebSockets for scripts. The connection is an upgraded request of the same
//! HTTP client as everything else, so proxy, certificates and cookies apply.

use futures_util::{SinkExt, StreamExt};
use tokio::sync::mpsc::UnboundedReceiver;
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::tungstenite::handshake::client::generate_key;
use tokio_tungstenite::tungstenite::handshake::derive_accept_key;
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;
use tokio_tungstenite::tungstenite::protocol::{CloseFrame, Message, Role};
use url::Url;

/// What the page asks of the socket.
pub enum Outgoing {
    Text(String),
    Binary(Vec<u8>),
    Close(u16, String),
}

/// What the page hears from it. `Closed` is always the last.
#[derive(Debug, PartialEq)]
pub enum Incoming {
    Open(String),
    Text(String),
    Binary(Vec<u8>),
    Failed(String),
    Closed(u16, String),
}

/// No close frame was exchanged.
const ABNORMAL: u16 = 1006;

async fn connect(
    client: reqwest::Client,
    url: &Url,
    protocols: &[String],
    origin: &str,
) -> Result<(WebSocketStream<reqwest::Upgraded>, String), String> {
    let mut address = url.clone();
    let scheme = match url.scheme() {
        "ws" => "http",
        "wss" => "https",
        other => return Err(format!("scheme not allowed: {other}")),
    };
    address.set_scheme(scheme).map_err(|()| "invalid address".to_owned())?;
    let key = generate_key();
    let mut request = client
        .get(address)
        .version(reqwest::Version::HTTP_11)
        .header("connection", "Upgrade")
        .header("upgrade", "websocket")
        .header("sec-websocket-version", "13")
        .header("sec-websocket-key", &key)
        .header("origin", origin);
    if !protocols.is_empty() {
        request = request.header("sec-websocket-protocol", protocols.join(", "));
    }
    let response = request.send().await.map_err(|e| e.to_string())?;
    if response.status() != reqwest::StatusCode::SWITCHING_PROTOCOLS {
        return Err(format!("HTTP {}", response.status()));
    }
    let header = |name| response.headers().get(name).and_then(|v| v.to_str().ok()).unwrap_or("").to_owned();
    if header("sec-websocket-accept") != derive_accept_key(key.as_bytes()) {
        return Err("wrong handshake answer".to_owned());
    }
    let protocol = header("sec-websocket-protocol");
    let stream = response.upgrade().await.map_err(|e| e.to_string())?;
    Ok((WebSocketStream::from_raw_socket(stream, Role::Client, None).await, protocol))
}

/// Runs a socket until either side closes it; dropping the sender of
/// `outgoing` closes it too.
pub async fn run(
    client: reqwest::Client,
    url: Url,
    protocols: Vec<String>,
    origin: String,
    mut outgoing: UnboundedReceiver<Outgoing>,
    emit: impl Fn(Incoming),
) {
    let (stream, protocol) = match connect(client, &url, &protocols, &origin).await {
        Ok(connected) => connected,
        Err(error) => {
            emit(Incoming::Failed(error));
            return emit(Incoming::Closed(ABNORMAL, String::new()));
        }
    };
    emit(Incoming::Open(protocol));
    let (mut sink, mut source) = stream.split();
    let mut listening = true;
    loop {
        tokio::select! {
            command = outgoing.recv(), if listening => {
                let message = match command {
                    Some(Outgoing::Text(text)) => Message::text(text),
                    Some(Outgoing::Binary(bytes)) => Message::binary(bytes),
                    Some(Outgoing::Close(code, reason)) => {
                        listening = false;
                        Message::Close(Some(CloseFrame { code: CloseCode::from(code), reason: reason.into() }))
                    }
                    // The page is gone.
                    None => {
                        let _ = sink.close().await;
                        return;
                    }
                };
                if sink.send(message).await.is_err() {
                    break;
                }
            }
            message = source.next() => match message {
                Some(Ok(Message::Text(text))) => emit(Incoming::Text(text.as_str().to_owned())),
                Some(Ok(Message::Binary(bytes))) => emit(Incoming::Binary(bytes.to_vec())),
                Some(Ok(Message::Close(frame))) => {
                    let (code, reason) = frame.map_or((1005, String::new()), |f| (f.code.into(), f.reason.as_str().to_owned()));
                    // Sends our half of the closing handshake.
                    let _ = sink.close().await;
                    return emit(Incoming::Closed(code, reason));
                }
                Some(Ok(_)) => {}
                Some(Err(_)) | None => break,
            },
        }
    }
    emit(Incoming::Failed("connection lost".to_owned()));
    emit(Incoming::Closed(ABNORMAL, String::new()));
}
