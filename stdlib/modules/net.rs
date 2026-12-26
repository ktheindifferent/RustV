// SPDX-License-Identifier: GPL-3.0-only
//! Native, asynchronous networking. Handles share their lifetime, including
//! explicit close, and never hold a standard mutex across a suspension.
use crate::error::Error;
use rustv_std::RvList;
use std::{future::Future, net::SocketAddr, sync::Arc, time::Duration};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{lookup_host, tcp, TcpListener, TcpStream, UdpSocket},
    sync::Mutex,
    time::timeout,
};

#[path = "net/net_websocket.rs"]
mod websocket;
pub use websocket::*;

fn error(e: impl std::fmt::Display) -> String {
    e.to_string()
}

#[path = "net/net_host.rs"]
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
    rv_udp_bind, rv_udp_receive, rv_udp_send, rv_ws_binary, rv_ws_close, rv_ws_receive, rv_ws_text,
};
#[cfg(feature = "full")]
pub(crate) async fn bind_address(value: String) -> Option<SocketAddr> {
    host::address(protocol::rv__literal(value).await?).ok()
}

pub type Datagram = protocol::rv_Datagram;
async fn deadline<T>(
    ms: u64,
    future: impl Future<Output = Result<T, String>>,
) -> Result<T, String> {
    timeout(Duration::from_millis(ms), future)
        .await
        .map_err(|_| "network operation timed out".to_string())?
}

// RustV owns the live reference and stop signal. Keep only an operation's
// temporary Arc across a suspension, including while acquiring a lock.
struct Shared<T> {
    state: protocol::rv__Socket<Arc<T>>,
}

impl<T> Clone for Shared<T> {
    fn clone(&self) -> Self {
        Self {
            state: self.state.clone(),
        }
    }
}

impl<T> Shared<T> {
    async fn new(socket: T) -> Self {
        Self {
            state: protocol::rv__socket(Arc::new(socket)).await,
        }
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
        let socket = protocol::rv__current(self.state.clone())
            .await
            .ok_or_else(&closed)?;
        interruptible(&self.state.p_stop, ms, operation(socket), closed).await
    }
}

async fn interruptible<R, E>(
    stop: &crate::task::Cancellation,
    ms: u64,
    operation: impl Future<Output = Result<R, E>>,
    closed: impl Fn() -> E,
) -> Result<Option<R>, E> {
    crate::task_channels::until(stop, timeout(Duration::from_millis(ms), operation))
        .await
        .ok_or_else(closed)?
        .map(|item| item.map(Some))
        .unwrap_or(Ok(None))
}

#[derive(Clone)]
pub struct Listener {
    pub p_address: String,
    pub p_port: u64,
    inner: Shared<TcpListener>,
}

pub async fn rv_listener_close(listener: Listener) {
    protocol::rv_listener_close(listener.inner.state).await;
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

async fn connection(socket: TcpStream) -> std::io::Result<Connection> {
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
        })
        .await,
    })
}

async fn accept(
    socket: Arc<TcpListener>,
    stop: crate::task::Cancellation,
    ms: u64,
) -> Result<Option<Connection>, String> {
    let incoming = async move {
        let (stream, _) = socket.accept().await.map_err(error)?;
        connection(stream).await.map_err(error)
    };
    interruptible(&stop, ms, incoming, || "socket closed".to_string()).await
}

pub async fn rv_tcp_accept(
    listener: Listener,
    milliseconds: u64,
) -> Result<Option<Connection>, String> {
    protocol::rv_tcp_accept(listener.inner.state, milliseconds, accept).await
}

pub async fn rv_tcp_close(stream: Connection) {
    protocol::rv_tcp_close(stream.inner.state).await;
}

#[derive(Clone)]
pub struct DatagramSocket {
    pub p_address: String,
    pub p_port: u64,
    inner: Shared<UdpSocket>,
}

pub async fn rv_udp_close(socket: DatagramSocket) {
    protocol::rv_udp_close(socket.inner.state).await;
}

#[cfg(test)]
fn run_socket_test(job: impl Future<Output = ()>) {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(job);
}

#[cfg(test)]
mod lifetime_tests {
    use super::*;
    use std::future::pending;

    #[test]
    fn close_interrupts_active_and_queued_operations() {
        super::run_socket_test(async {
            let shared = Shared::new(Mutex::new(())).await;
            let copy = shared.clone();
            let first = shared.wait(60_000, |state| async move {
                let _held = state.lock().await;
                pending::<Result<(), String>>().await
            });
            let queued = copy.wait(60_000, |state| async move {
                let _held = state.lock().await;
                Ok(())
            });
            let mut first = std::pin::pin!(first);
            let mut queued = std::pin::pin!(queued);
            // Poll each waiter once before the close and once afterwards.
            std::future::poll_fn(|cx| {
                assert!(first.as_mut().poll(cx).is_pending(), "active read completed");
                assert!(queued.as_mut().poll(cx).is_pending(), "queued read acquired the lock");
                std::task::Poll::Ready(())
            }).await;
            protocol::rv__disconnect(shared.state.clone()).await;
            std::future::poll_fn(|cx| {
                for outcome in [first.as_mut().poll(cx), queued.as_mut().poll(cx)] {
                    let std::task::Poll::Ready(result) = outcome else {
                        panic!("close failed to wake a waiter");
                    };
                    assert_eq!(result.unwrap_err(), "socket closed");
                }
                std::task::Poll::Ready(())
            }).await;
            let result = copy
                .wait(0, |_| -> std::future::Ready<Result<(), String>> {
                    panic!("dispatched after close")
                })
                .await;
            assert_eq!(result.unwrap_err(), "socket closed");
        });
    }
}
