// SPDX-License-Identifier: GPL-3.0-only
//! Native transport for the RustV WebSocket codec. Keep the read buffer,
//! partial messages, and the write cursor with the shared connection.
use super::{deadline, error, Listener, Shared};
use std::sync::Arc;
use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, ReadHalf, WriteHalf},
    net::TcpStream,
    sync::Mutex,
};
use tokio_rustls::{rustls::pki_types::ServerName, TlsConnector};

mod codec {
    include!(concat!(env!("RUSTV_CORE_DIR"), "/websocket.rs"));
}
use codec::rustv::{
    self as protocol,
    native::{Buffer, View},
};

trait Transport: AsyncRead + AsyncWrite + Unpin + Send {}
impl<T: AsyncRead + AsyncWrite + Unpin + Send> Transport for T {}
type Wire = Box<dyn Transport>;

async fn read_more(
    stream: &mut (impl AsyncRead + Unpin),
    data: &mut Vec<u8>,
) -> Result<(), String> {
    data.reserve(8192);
    if stream.take(16384).read_buf(data).await.map_err(error)? == 0 {
        return Err("WebSocket connection ended without a close frame".into());
    }
    Ok(())
}

// Preserve bytes after CRLF CRLF. The opening frame may already be in
// the same TCP segment as the upgrade response.
async fn headers(
    stream: &mut (impl AsyncRead + Unpin),
    data: &mut Vec<u8>,
) -> Result<String, String> {
    loop {
        let previous = data.len() as u64;
        read_more(stream, data).await?;
        if let Some(end) = protocol::rv_handshake_end(View::Read(data), previous)? {
            let text = String::from_utf8_lossy(&data[..end as usize]).into_owned();
            data.drain(..end as usize);
            return Ok(text);
        }
    }
}

fn random<const N: usize>() -> Result<Arc<[u8]>, String> {
    let mut bytes = [0; N];
    aws_lc_rs::rand::fill(&mut bytes).map_err(|_| "random source unavailable")?;
    Ok(bytes.into())
}

fn packet(server: bool, kind: u64, data: &[u8]) -> Result<Vec<u8>, String> {
    let mask = if server {
        Arc::from([])
    } else {
        random::<4>()?
    };
    let header = protocol::rv_header(kind, data.len() as u64, mask.clone())?;
    let mut frame = Vec::with_capacity(header.len() + data.len());
    frame.extend_from_slice(&header);
    frame.extend_from_slice(data);
    if !server {
        protocol::rv_mask(Buffer::new(&mut frame[header.len()..]), View::Read(&mask));
    }
    Ok(frame)
}

struct Writer {
    stream: WriteHalf<Wire>,
    pending: Vec<u8>,
    sent: usize,
    closing: bool,
}

impl Writer {
    // A receive can time out while flushing a pong. Keep each completed
    // write visible so that a later send or receive can finish the frame.
    async fn flush(&mut self) -> Result<(), String> {
        if self.pending.is_empty() {
            return Ok(());
        }
        while self.sent < self.pending.len() {
            let n = self
                .stream
                .write(&self.pending[self.sent..])
                .await
                .map_err(error)?;
            if n == 0 {
                return Err("WebSocket write made no progress".into());
            }
            self.sent += n;
        }
        self.stream.flush().await.map_err(error)?;
        self.pending = Vec::new();
        self.sent = 0;
        Ok(())
    }

    async fn send(&mut self, item: &mut Option<Vec<u8>>, closing: bool) -> Result<(), String> {
        self.flush().await?;
        if self.closing && item.is_some() {
            return Err("socket closed".into());
        }
        if let Some(packet) = item.take() {
            self.pending = packet;
            self.closing = closing;
            self.flush().await?;
        }
        Ok(())
    }
}

struct Reply {
    packet: Option<Vec<u8>>,
    close: Option<Message>,
}

struct Reader {
    stream: ReadHalf<Wire>,
    server: bool,
    data: Vec<u8>,
    start: usize,
    active: u64,
    fragments: Vec<u8>,
    reply: Option<Reply>,
}

enum Step {
    NeedBytes,
    Continue,
    Deliver(Message),
}

impl Reader {
    fn advance(&mut self) -> Result<Step, String> {
        let remaining = &mut self.data[self.start..];
        let Some(frame) = protocol::rv_next_frame(
            View::Read(remaining),
            self.server,
            self.active,
            self.fragments.len() as u64,
        )?
        else {
            return Ok(Step::NeedBytes);
        };
        let end = (frame.p_header + frame.p_size) as usize;
        let (prefix, payload) = remaining[..end].split_at_mut(frame.p_header as usize);
        self.start += end;
        if self.server {
            protocol::rv_mask(
                Buffer::new(payload),
                View::Read(&prefix[prefix.len() - 4..]),
            );
        }
        self.active = frame.p_active;
        if frame.p_append {
            self.fragments.extend_from_slice(payload);
        }
        if !frame.p_deliver {
            if frame.p_reply != 0 {
                self.reply = Some(Reply {
                    packet: Some(packet(self.server, frame.p_reply, payload)?),
                    close: None,
                });
            }
            return Ok(Step::Continue);
        }
        let body = if frame.p_append {
            Arc::from(std::mem::take(&mut self.fragments))
        } else {
            Arc::from(&*payload)
        };
        let item = protocol::rv_complete(frame.p_kind, body)?;
        let message = Message {
            p_kind: item.p_kind,
            p_text: item.p_text,
            p_data: item.p_data,
            p_code: item.p_code,
        };
        if frame.p_reply != 0 {
            self.reply = Some(Reply {
                packet: Some(packet(self.server, frame.p_reply, payload)?),
                close: Some(message),
            });
            return Ok(Step::Continue);
        }
        Ok(Step::Deliver(message))
    }

    async fn receive(&mut self, output: &Mutex<Writer>) -> Result<Message, String> {
        loop {
            if let Some(reply) = self.reply.as_mut() {
                let mut writer = output.lock().await;
                let sent = writer.send(&mut reply.packet, reply.close.is_some()).await;
                if let Some(close) = reply.close.take() {
                    return Ok(close);
                }
                sent?;
                self.reply = None;
            }
            match self.advance()? {
                Step::Deliver(message) => return Ok(message),
                Step::Continue => continue,
                Step::NeedBytes => {
                    // Compact only between reads, even if hundreds of
                    // short frames arrived in the same read.
                    if self.start != 0 {
                        self.data.drain(..self.start);
                        self.start = 0;
                    }
                    read_more(&mut self.stream, &mut self.data).await?;
                }
            }
        }
    }
}

struct Duplex {
    input: Mutex<Reader>,
    output: Mutex<Writer>,
}

#[derive(Clone)]
pub struct WebSocket(Shared<Duplex>, bool);

impl WebSocket {
    async fn new(socket: Wire, server: bool, data: Vec<u8>) -> Self {
        let (input, output) = tokio::io::split(socket);
        Self(
            Shared::new(Duplex {
                input: Mutex::new(Reader {
                    stream: input,
                    server,
                    data,
                    start: 0,
                    active: 0,
                    fragments: Vec::new(),
                    reply: None,
                }),
                output: Mutex::new(Writer {
                    stream: output,
                    pending: Vec::new(),
                    sent: 0,
                    closing: false,
                }),
            })
            .await,
            server,
        )
    }

    // Only the opening protocol has a reference to the socket here.
    // The outer listener or connect deadline covers every await.
    async fn opening(&self) -> Result<Arc<Duplex>, String> {
        super::protocol::rv__current(self.0.state.clone())
            .await
            .ok_or_else(|| "socket closed".to_string())
    }
}

#[derive(Clone)]
pub struct Message {
    pub p_kind: String,
    pub p_text: String,
    pub p_data: Arc<[u8]>,
    pub p_code: u64,
}
fn tls() -> Result<TlsConnector, String> {
    // The full SDK can link multiple rustls providers. Choose one explicitly
    // here without changing the process default for the application's clients.
    let roots = rustls::RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    let provider = rustls::crypto::aws_lc_rs::default_provider();
    let client = rustls::ClientConfig::builder_with_provider(Arc::new(provider))
        .with_safe_default_protocol_versions()
        .map_err(error)?
        .with_root_certificates(roots)
        .with_no_client_auth();
    Ok(TlsConnector::from(Arc::new(client)))
}

pub async fn rv_ws_connect(address: String, milliseconds: u64) -> Result<WebSocket, String> {
    let url = crate::url::rustv::rv__url_socket(address)?;
    deadline(
        milliseconds,
        super::protocol::rv_ws_connect(
            url.p_hostname,
            url.p_port,
            url.p_tls,
            url.p_authority,
            url.p_target,
        ),
    )
    .await
}

pub async fn rv_ws_accept(
    listener: Listener,
    milliseconds: u64,
) -> Result<Option<WebSocket>, String> {
    listener
        .inner
        .wait(milliseconds, |inner| async move {
            let (tcp, _) = inner.accept().await.map_err(error)?;
            let socket = WebSocket::new(Box::new(tcp), true, Vec::new()).await;
            super::protocol::rv_ws_accept(socket).await
        })
        .await
}

pub(super) async fn rv_ws_request(
    authority: String,
    path: String,
) -> Result<(String, String), String> {
    let request = protocol::rv_request(authority, path, random::<16>()?)?;
    Ok((request.p_data, request.p_accept))
}

pub(super) async fn rv_ws_open(
    hostname: String,
    port: u64,
    secure: bool,
) -> Result<WebSocket, String> {
    let host = hostname.trim_matches(['[', ']']);
    let port = u16::try_from(port).map_err(error)?;
    let tcp = TcpStream::connect((host, port)).await.map_err(error)?;
    let socket: Wire = if secure {
        let name = ServerName::try_from(host.to_owned()).map_err(error)?;
        Box::new(tls()?.connect(name, tcp).await.map_err(error)?)
    } else {
        Box::new(tcp)
    };
    Ok(WebSocket::new(socket, false, Vec::new()).await)
}

pub(super) async fn rv_ws_headers(socket: WebSocket) -> Result<String, String> {
    let opening = socket.opening().await?;
    let mut reader = opening.input.lock().await;
    let Reader { stream, data, .. } = &mut *reader;
    headers(stream, data).await
}

pub(super) async fn rv_ws_handshake(socket: WebSocket, data: String) -> Result<(), String> {
    let opening = socket.opening().await?;
    let mut writer = opening.output.lock().await;
    writer
        .stream
        .write_all(data.as_bytes())
        .await
        .map_err(error)?;
    writer.stream.flush().await.map_err(error)
}

pub(super) async fn rv_ws_validate(response: String, expected: String) -> Result<(), String> {
    protocol::rv_check_response(response, expected)
}

pub(super) async fn rv_ws_response(request: String) -> Result<String, String> {
    protocol::rv_response(request)
}

pub(super) async fn rv_ws_rejection(reason: String) -> String {
    protocol::rv_rejection(reason)
}

pub(super) async fn rv_ws_send(
    socket: WebSocket,
    kind: u64,
    words: Option<String>,
    data: Arc<[u8]>,
    ms: u64,
) -> Result<Result<bool, String>, String> {
    let body = words.as_deref().map(str::as_bytes).unwrap_or(&data);
    let mut frame = Some(packet(socket.1, kind, body)?);
    let written = socket
        .0
        .wait(ms, |stream| async move {
            stream.output.lock().await.send(&mut frame, kind == 8).await
        })
        .await;
    Ok(written.map(|value| value.is_some()))
}

pub(super) async fn rv_ws_next(socket: WebSocket, ms: u64) -> Result<Option<Message>, String> {
    socket
        .0
        .wait(ms, |stream| async move {
            stream.input.lock().await.receive(&stream.output).await
        })
        .await
}

pub(super) async fn rv_ws_disconnect(socket: WebSocket) {
    super::protocol::rv__disconnect(socket.0.state).await;
}

#[cfg(test)]
mod tests {
    use super::super::{rv_ws_binary, rv_ws_receive, rv_ws_text};
    use super::*;
    use tokio::io::duplex;

    #[tokio::test]
    async fn invalid_size_does_not_poison_the_writer() {
        let (wire, mut remote) = duplex(16);
        let socket = WebSocket::new(Box::new(wire), true, Vec::new()).await;
        let invalid: Arc<[u8]> = vec![0; 4 * 1024 * 1024 + 1].into();
        assert_eq!(
            rv_ws_binary(socket.clone(), invalid, 100)
                .await
                .unwrap_err(),
            "WebSocket message exceeds 4 MiB"
        );
        rv_ws_text(socket, "ok".into(), 100).await.unwrap();
        let mut frame = [0; 4];
        remote.read_exact(&mut frame).await.unwrap();
        assert_eq!(&frame, b"\x81\x02ok");
    }

    // A three-byte queue stops in the middle of the pong. The next
    // receive must finish that frame before handling the text message.
    #[tokio::test]
    async fn partial_pong_survives_timeout() {
        let (wire, mut remote) = duplex(3);
        let mut input = packet(false, 9, b"abcdef").unwrap();
        input.extend(packet(false, 1, b"ok").unwrap());
        let socket = WebSocket::new(Box::new(wire), true, input).await;
        assert!(rv_ws_receive(socket.clone(), 10).await.unwrap().is_none());
        let mut reply = [0; 8];
        let (item, bytes) = tokio::join!(
            rv_ws_receive(socket, 1000),
            tokio::time::timeout(
                std::time::Duration::from_secs(1),
                remote.read_exact(&mut reply)
            ),
        );
        assert_eq!(bytes.unwrap().unwrap(), reply.len());
        assert_eq!(reply, *b"\x8a\x06abcdef");
        assert_eq!(item.unwrap().unwrap().p_text, "ok");
    }

    #[tokio::test]
    async fn partial_data_send_closes_every_handle() {
        let (wire, _remote) = duplex(3);
        let socket = WebSocket::new(Box::new(wire), true, vec![]).await;
        assert_eq!(
            rv_ws_text(socket.clone(), "abcdef".into(), 10)
                .await
                .unwrap_err(),
            "network write timed out"
        );
        assert_eq!(
            rv_ws_binary(socket, Arc::from([]), 10).await.unwrap_err(),
            "socket closed"
        );
    }
}
