// SPDX-License-Identifier: GPL-3.0-only
//! Native, asynchronous networking. Handles share their lifetime, including
//! explicit close, and never hold a standard mutex across a suspension.
use crate::error::Error;
use rustv_std::RvList;
use std::{future::Future, net::SocketAddr, sync::Arc, time::Duration};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{lookup_host, tcp, TcpListener, TcpStream, UdpSocket},
    sync::{watch, Mutex},
    time::timeout,
};

#[path = "net_websocket.rs"]
mod websocket;
pub use websocket::*;

fn error(e: impl std::fmt::Display) -> String {
    e.to_string()
}

#[path = "net_host.rs"]
mod host;

#[allow(unused, nonstandard_style)]
mod protocol {
    use super::host;
    use crate as rustv_modules;
    use rustv_std::prelude::*;
    include!(concat!(env!("RUSTV_CORE_DIR"), "/net.rs"));
}
pub use protocol::{
    rv_resolve, rv_tcp_connect, rv_tcp_connect_detailed, rv_tcp_finish, rv_tcp_listen, rv_tcp_read,
    rv_tcp_read_detailed, rv_tcp_read_exact, rv_tcp_receive_frame, rv_tcp_send_frame, rv_tcp_write,
    rv_udp_bind, rv_udp_receive, rv_udp_send,
};
pub type Datagram = protocol::rv_Datagram;
async fn deadline<T>(
    ms: u64,
    future: impl Future<Output = Result<T, String>>,
) -> Result<T, String> {
    timeout(Duration::from_millis(ms), future)
        .await
        .map_err(|_| "network operation timed out".to_string())?
}

// The watch channel holds the only long-lived socket reference. Closing it
// drops the socket even if a program keeps copies of a handle in scope.
struct Shared<T>(watch::Sender<Option<Arc<T>>>);

impl<T> Clone for Shared<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<T> Shared<T> {
    fn new(socket: T) -> Self {
        Self(watch::channel(Some(Arc::new(socket))).0)
    }

    fn close(&self) {
        self.0.send_replace(None);
    }

    async fn wait<R, F: Future<Output = Result<R, String>>>(
        &self,
        ms: u64,
        operation: impl FnOnce(Arc<T>) -> F,
    ) -> Result<Option<R>, String> {
        self.wait_with(ms, operation, || "socket closed".to_string())
            .await
    }

    async fn wait_with<R, E, F: Future<Output = Result<R, E>>>(
        &self,
        ms: u64,
        operation: impl FnOnce(Arc<T>) -> F,
        closed: impl Fn() -> E,
    ) -> Result<Option<R>, E> {
        let mut state = self.0.subscribe();
        let socket = state.borrow_and_update().clone().ok_or_else(&closed)?;
        tokio::select! {
            biased;
            _ = state.changed() => Err(closed()),
            result = timeout(Duration::from_millis(ms), operation(socket)) => {
                result.map(|item| item.map(Some)).unwrap_or(Ok(None))
            },
        }
    }

    // A timed-out write may have transmitted only part of a frame. Prevent
    // callers from appending another message to that incomplete stream.
    async fn write<F: Future<Output = Result<(), String>>>(
        &self,
        ms: u64,
        operation: impl FnOnce(Arc<T>) -> F,
    ) -> Result<(), String> {
        match self.wait(ms, operation).await {
            Ok(Some(())) => Ok(()),
            failure => {
                self.close();
                Err(failure
                    .err()
                    .unwrap_or_else(|| "network write timed out".into()))
            }
        }
    }
}

#[derive(Clone)]
pub struct Listener {
    pub p_address: String,
    pub p_port: u64,
    inner: Shared<TcpListener>,
}

pub async fn rv_listener_close(listener: Listener) {
    listener.inner.close();
}

// Hold incomplete messages on the connection. A timeout can cancel a future
// during any read, so only drain after receiving the complete message.
struct Input {
    half: tcp::OwnedReadHalf,
    pending: std::collections::VecDeque<u8>,
}

impl Input {
    async fn fill(&mut self, needed: usize) -> Result<(), String> {
        if self.pending.len() >= needed {
            return Ok(());
        }
        let mut buffer = vec![0u8; needed.min(8192)];
        while self.pending.len() < needed {
            let limit = buffer.len().min(needed - self.pending.len());
            let read = self.half.read(&mut buffer[..limit]).await.map_err(error)?;
            if read == 0 {
                return Err("connection ended before the complete TCP message arrived".into());
            }
            self.pending.extend(&buffer[..read]);
        }
        Ok(())
    }

    fn take(&mut self, count: usize) -> Arc<[u8]> {
        self.pending.drain(..count).collect()
    }
}

struct Duplex {
    input: Mutex<Input>,
    output: Mutex<tcp::OwnedWriteHalf>,
}

#[derive(Clone)]
pub struct Connection {
    pub p_address: String,
    pub p_peer: String,
    inner: Shared<Duplex>,
}

fn connection(socket: TcpStream) -> std::io::Result<Connection> {
    let local = socket.local_addr()?;
    let peer = socket.peer_addr()?;
    let (input, output) = socket.into_split();
    Ok(Connection {
        p_address: local.to_string(),
        p_peer: peer.to_string(),
        inner: Shared::new(Duplex {
            input: Mutex::new(Input {
                half: input,
                pending: Default::default(),
            }),
            output: Mutex::new(output),
        }),
    })
}

pub async fn rv_tcp_accept(
    listener: Listener,
    milliseconds: u64,
) -> Result<Option<Connection>, String> {
    listener
        .inner
        .wait(milliseconds, |socket| async move {
            connection(socket.accept().await.map_err(error)?.0).map_err(error)
        })
        .await
}

pub async fn rv_tcp_close(stream: Connection) {
    stream.inner.close();
}

#[derive(Clone)]
pub struct DatagramSocket {
    pub p_address: String,
    pub p_port: u64,
    inner: Shared<UdpSocket>,
}

pub async fn rv_udp_close(socket: DatagramSocket) {
    socket.inner.close();
}
