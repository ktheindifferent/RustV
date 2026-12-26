// SPDX-License-Identifier: GPL-3.0-only
//! Stream ownership for the RustV HTTP/1 client. Only return a socket to
//! the pool after consuming exactly one complete, reusable response.
use super::{policy, rv__Wire as Wire, CLOSED, TIMEOUT, TOO_LARGE};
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

trait Socket: AsyncRead + AsyncWrite + Send + Unpin {}
impl<S: AsyncRead + AsyncWrite + Send + Unpin> Socket for S {}
type Connection = Box<dyn Socket>;

#[derive(Clone, PartialEq)]
struct Peer {
    tls: bool,
    host: String,
    port: u16,
}

fn connector() -> Result<Arc<rustls::ClientConfig>, String> {
    static CLIENT: OnceLock<Result<Arc<rustls::ClientConfig>, String>> = OnceLock::new();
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
            Ok(Arc::new(config))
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
        let stream = crate::tls_client::connect(connector, name, socket)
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
    limit: u64,
}

impl Pool {
    pub(super) fn new(limit: Option<u64>) -> Self {
        Self {
            idle: Arc::default(),
            limit: policy::rv__idle_capacity(limit),
        }
    }

    pub(super) fn shared() -> Self {
        static POOL: OnceLock<Pool> = OnceLock::new();
        POOL.get_or_init(|| Self::new(None)).clone()
    }

    fn take(&self, peer: &Peer) -> Option<Connection> {
        let mut idle = self.idle.lock().ok()?;
        let now = Instant::now();
        let (expired, slot) = policy::rv__idle_slot(
            idle.len() as u64,
            |i| now.saturating_duration_since(idle[i as usize].since).as_secs(),
            |i| idle[i as usize].peer == *peer,
        );
        idle.drain(..expired as usize);
        Some(idle.remove(slot? as usize)?.socket)
    }

    fn put(&self, peer: Peer, socket: Connection) {
        let Ok(mut idle) = self.idle.lock() else {
            return;
        };
        let Some(remove) = policy::rv__idle_evict(idle.len() as u64, self.limit) else {
            return;
        };
        idle.drain(..remove as usize);
        idle.push_back(Idle {
            peer,
            socket,
            since: Instant::now(),
        });
    }

    // Poll each candidate once outside the lock. Only Pending means
    // there is no leftover input, close or error from the last request.
    async fn reuse(&self, peer: &Peer) -> Option<Connection> {
        poll_fn(|cx| {
            let mut candidate = None;
            let quiet = policy::rv__idle_probe(|| {
                candidate = self.take(peer);
                let socket = candidate.as_mut()?;
                let mut byte = [0];
                let mut probe = ReadBuf::new(&mut byte);
                Some(std::pin::Pin::new(socket).poll_read(cx, &mut probe).is_pending())
            });
            Poll::Ready(if quiet { candidate } else { None })
        }).await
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

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::duplex;

    #[test]
    fn reuse_skips_readable_and_closed_sockets_without_mixing_peers() {
        tokio::runtime::Builder::new_current_thread().enable_time().build().unwrap().block_on(async {
            timeout(Duration::from_secs(5), async {
                let peer = Peer { host: "local".into(), tls: false, port: 80 };
                let secure = Peer { tls: true, ..peer.clone() };
                let pool = Pool::new(Some(5));
                let (first, mut oldest) = duplex(8);
                let (next, mut latest) = duplex(8);
                let (other, mut protected) = duplex(8);
                let (dirty, mut sender) = duplex(8);
                let (closed, remote) = duplex(8);
                pool.put(peer.clone(), Box::new(first));
                pool.put(peer.clone(), Box::new(next));
                pool.put(secure.clone(), Box::new(other));
                pool.put(peer.clone(), Box::new(dirty));
                pool.put(peer.clone(), Box::new(closed));
                sender.write_all(b"stale").await.unwrap();
                drop(remote);

                pool.reuse(&peer).await.unwrap().write_all(b"a").await.unwrap();
                assert_eq!(latest.read_u8().await.unwrap(), b'a');
                assert_eq!(sender.read(&mut [0]).await.unwrap(), 0);
                pool.reuse(&peer).await.unwrap().write_all(b"b").await.unwrap();
                assert_eq!(oldest.read_u8().await.unwrap(), b'b');
                assert!(pool.reuse(&peer).await.is_none());
                pool.reuse(&secure).await.unwrap().write_all(b"c").await.unwrap();
                assert_eq!(protected.read_u8().await.unwrap(), b'c');
            }).await.unwrap()
        });
    }

    #[test]
    fn bounded_pool_drops_the_oldest_before_returning_a_socket() {
        let peer = Peer { host: "local".into(), tls: false, port: 80 };
        let mut other = peer.clone();
        other.port = 81;
        let pool = Pool::new(Some(1));
        pool.put(peer.clone(), Box::new(duplex(8).0));
        pool.put(other.clone(), Box::new(duplex(8).0));
        assert!(pool.take(&peer).is_none());
        assert!(pool.take(&other).is_some());
        let disabled = Pool::new(Some(0));
        disabled.put(peer.clone(), Box::new(duplex(8).0));
        assert!(disabled.take(&peer).is_none());
    }
}
