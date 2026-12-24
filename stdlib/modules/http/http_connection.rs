// SPDX-License-Identifier: GPL-3.0-only
//! Stream ownership for the RustV HTTP/1 client. Only return a socket to
//! the pool after consuming exactly one complete, reusable response.
use super::{rv__Wire as Wire, CLOSED, TIMEOUT, TOO_LARGE};
use crate::http_stream as codec;
use rustls::pki_types::ServerName;
use std::{
    collections::VecDeque,
    future::poll_fn,
    sync::{Arc, Mutex, OnceLock},
    task::Poll,
    time::Duration,
};
use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, ReadBuf},
    net::TcpStream,
    time::{timeout, Instant},
};
use tokio_rustls::TlsConnector;

trait Socket: AsyncRead + AsyncWrite + Send + Unpin {}
impl<S: AsyncRead + AsyncWrite + Send + Unpin> Socket for S {}
type Connection = Box<dyn Socket>;

#[derive(Clone, PartialEq)]
struct Peer {
    tls: bool,
    host: String,
    port: u16,
}

fn connector() -> Result<TlsConnector, String> {
    static CLIENT: OnceLock<Result<TlsConnector, String>> = OnceLock::new();
    CLIENT
        .get_or_init(|| {
            // Select the same platform trust policy on full and portable hosts.
            let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
            let verifier = rustls_platform_verifier::Verifier::new(provider.clone())
                .map_err(|e| e.to_string())?;
            let mut config = rustls::ClientConfig::builder_with_provider(provider)
                .with_safe_default_protocol_versions()
                .map_err(|e| e.to_string())?
                .dangerous()
                .with_custom_certificate_verifier(Arc::new(verifier))
                .with_no_client_auth();
            config.alpn_protocols = vec![b"http/1.1".to_vec()];
            Ok(TlsConnector::from(Arc::new(config)))
        })
        .clone()
}

impl Peer {
    async fn connect(&self) -> Result<Connection, String> {
        let host = self
            .host
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .unwrap_or(&self.host);
        let socket = TcpStream::connect((host, self.port))
            .await
            .map_err(|e| e.to_string())?;
        let _ = socket.set_nodelay(true);
        if !self.tls {
            return Ok(Box::new(socket));
        }
        let name = ServerName::try_from(host.to_owned()).map_err(|_| "invalid TLS server name")?;
        let connector = rustv_std::worker(connector).await?;
        let stream = connector
            .connect(name, socket)
            .await
            .map_err(|e| e.to_string())?;
        Ok(Box::new(stream))
    }
}

struct Idle {
    peer: Peer,
    since: Instant,
    socket: Connection,
}

#[derive(Clone)]
pub(super) struct Pool {
    idle: Arc<Mutex<VecDeque<Idle>>>,
    limit: usize,
}

impl Pool {
    pub(super) fn new(limit: usize) -> Self {
        Self {
            idle: Arc::default(),
            limit: limit.min(256),
        }
    }

    pub(super) fn shared() -> Self {
        static POOL: OnceLock<Pool> = OnceLock::new();
        POOL.get_or_init(|| Self::new(32)).clone()
    }

    fn take(&self, peer: &Peer) -> Option<Connection> {
        let mut idle = self.idle.lock().ok()?;
        while idle
            .front()
            .is_some_and(|entry| entry.since.elapsed() >= Duration::from_secs(90))
        {
            idle.pop_front();
        }
        let slot = idle.iter().rposition(|entry| entry.peer == *peer)?;
        Some(idle.remove(slot)?.socket)
    }

    fn put(&self, peer: Peer, socket: Connection) {
        let Ok(mut idle) = self.idle.lock() else {
            return;
        };
        if idle.len() >= self.limit {
            idle.pop_front();
        }
        idle.push_back(Idle {
            peer,
            socket,
            since: Instant::now(),
        });
    }

    // Never let leftover input, a close or a pending TLS alert on an
    // idle connection become the response to a new request.
    async fn reuse(&self, peer: &Peer) -> Option<Connection> {
        while let Some(mut socket) = self.take(peer) {
            let clean = poll_fn(|cx| {
                let mut byte = [0];
                let mut probe = ReadBuf::new(&mut byte);
                Poll::Ready(
                    std::pin::Pin::new(&mut socket)
                        .poll_read(cx, &mut probe)
                        .is_pending(),
                )
            })
            .await;
            if clean {
                return Some(socket);
            }
        }
        None
    }
}

pub(super) struct Incoming {
    pub(super) head: codec::ResponseHead,
    pub(super) length: Option<u64>,
    pool: Pool,
    peer: Peer,
    socket: Option<Connection>,
    parser: codec::Receiver,
    pending: Arc<[u8]>,
}

async fn read(socket: &mut Connection) -> Result<Arc<[u8]>, String> {
    let mut block = [0; 16384];
    let n = socket.read(&mut block).await.map_err(|e| e.to_string())?;
    Ok(Arc::from(&block[..n]))
}

async fn send(socket: &mut Connection, wire: &Wire) -> std::io::Result<()> {
    socket.write_all(&wire.p_head).await?;
    socket.write_all(&wire.p_body).await?;
    socket.flush().await
}

impl Incoming {
    // A connect failure is eligible for a bounded retry. A malformed
    // response is not. Never include a request target or headers in errors.
    pub(super) async fn start(pool: Pool, wire: Wire) -> Result<Self, (String, bool)> {
        let peer = Peer {
            tls: wire.p_secure,
            host: wire.p_hostname.clone(),
            port: u16::try_from(wire.p_port).map_err(|_| ("invalid HTTP port".into(), false))?,
        };
        let mut reused = pool.reuse(&peer).await;
        let (mut socket, mut block) = loop {
            let retry = reused.is_some()
                && wire.p_body.is_empty()
                && matches!(wire.p_method.as_str(), "GET" | "HEAD");
            let mut socket = match reused.take() {
                Some(socket) => socket,
                None => timeout(Duration::from_secs(15), peer.connect())
                    .await
                    .map_err(|_| (TIMEOUT.to_owned(), true))?
                    .map_err(|e| (e, true))?,
            };
            if let Err(e) = send(&mut socket, &wire).await {
                if retry {
                    continue;
                }
                return Err((e.to_string(), false));
            }
            match read(&mut socket).await {
                Ok(first) if !first.is_empty() => break (socket, first),
                _ if retry => continue,
                Err(e) => return Err((e, false)),
                _ => return Err((CLOSED.to_owned(), false)),
            }
        };
        let mut parser = codec::rv_receiver(wire.p_method, u64::MAX)
            .await
            .map_err(|e| (e, false))?;
        loop {
            let rest;
            let length;
            (parser, rest, length) = codec::rv__client_head(parser, block)
                .await
                .map_err(|e| (e, false))?;
            if let Some(head) = parser.p_head.clone() {
                let mut response = Self {
                    head,
                    length,
                    pool,
                    peer,
                    socket: Some(socket),
                    parser,
                    pending: rest,
                };
                response.finish();
                return Ok(response);
            }
            block = read(&mut socket).await.map_err(|e| (e, false))?;
            if block.is_empty() {
                return Err((CLOSED.to_owned(), false));
            }
        }
    }

    fn finish(&mut self) {
        if !self.parser.p_complete {
            return;
        }
        let Some(socket) = self.socket.take() else {
            return;
        };
        if self.parser.p_reusable && self.pending.is_empty() {
            self.pool.put(self.peer.clone(), socket);
        }
    }

    pub(super) fn complete(&self) -> bool {
        self.parser.p_complete
    }

    pub(super) async fn chunk(&mut self, remaining: u64) -> Result<Option<Arc<[u8]>>, String> {
        if self.length.is_some_and(|n| n > remaining) {
            return Err(TOO_LARGE.into());
        }
        while let Some(socket) = self.socket.as_mut() {
            if self.pending.is_empty() {
                self.pending = read(socket).await?;
                if self.pending.is_empty() {
                    self.parser = codec::rv_end_response(self.parser.clone()).await?;
                    self.finish();
                    return Ok(None);
                }
            }
            // Retain both inputs across suspension. A cancelled read can
            // resume from the last committed parser checkpoint.
            let next = codec::rv__client_body(self.parser.clone(), self.pending.clone()).await?;
            self.parser = next.p_state;
            self.pending = next.p_rest;
            self.finish();
            if !next.p_data.is_empty() {
                if let Some(count) = &mut self.length {
                    *count -= next.p_data.len() as u64;
                }
                return Ok(Some(next.p_data));
            }
        }
        Ok(None)
    }
}
