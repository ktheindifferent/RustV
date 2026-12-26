// SPDX-License-Identifier: GPL-3.0-only
//! Native socket primitives. A shared RustV slot owns each connection.
//! Hold its read or write lock across a complete operation.
pub(super) use super::websocket::{
    rv_ws_disconnect, rv_ws_handshake, rv_ws_headers, rv_ws_next, rv_ws_open, rv_ws_rejection,
    rv_ws_request, rv_ws_response, rv_ws_send, rv_ws_validate,
};
use super::{
    protocol::{rv__Endpoint as Endpoint, rv__TcpPart as Part},
    *,
};
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddrV6};

pub(super) fn address(value: Endpoint) -> Result<SocketAddr, String> {
    let port = u16::try_from(value.p_port).map_err(error)?;
    let bytes = value.p_address.as_ref();
    if let Ok(v4) = <[u8; 4]>::try_from(bytes) {
        Ok(SocketAddr::new(Ipv4Addr::from(v4).into(), port))
    } else {
        let v6 = <[u8; 16]>::try_from(bytes).map_err(error)?;
        let scope = u32::try_from(value.p_scope).map_err(error)?;
        Ok(SocketAddrV6::new(Ipv6Addr::from(v6), port, 0, scope).into())
    }
}

pub(super) async fn rv_lookup(
    name: String,
    port: u64,
    ms: u64,
) -> Result<Option<RvList<String>>, String> {
    let port = u16::try_from(port).map_err(error)?;
    let Ok(result) = timeout(
        Duration::from_millis(ms),
        lookup_host((name.as_str(), port)),
    )
    .await
    else {
        return Ok(None);
    };
    let addresses = result
        .map_err(error)?
        .map(|addr| addr.to_string())
        .collect();
    Ok(Some(RvList::from_vec(addresses)))
}

pub(super) async fn rv_listen(bind: Endpoint) -> Result<Listener, String> {
    let socket = TcpListener::bind(address(bind)?).await.map_err(error)?;
    let local = socket.local_addr().map_err(error)?;
    Ok(Listener {
        p_address: local.to_string(),
        p_port: u64::from(local.port()),
        inner: Shared::new(socket).await,
    })
}

pub(super) async fn rv_issue(operation: String, kind: String, detail: String) -> Error {
    Error::failure(&operation, &kind, detail)
}

pub(super) async fn rv_connect(name: String, ms: u64) -> Result<Option<Connection>, Error> {
    let result = timeout(Duration::from_millis(ms), TcpStream::connect(name)).await;
    let Ok(stream) = result else {
        return Ok(None);
    };
    let socket = stream.map_err(|e| Error::native("connect TCP", e))?;
    connection(socket)
        .await
        .map(Some)
        .map_err(|e| Error::native("connect TCP", e))
}

// The original slot has already been retired when a TLS byte is written.
// Do not proceed if an old operation still owns the socket or buffered input.
pub(super) async fn rv_secure(
    stream: Connection,
    hostname: String,
    authority: Option<Arc<[u8]>>,
    ms: u64,
) -> Result<Connection, String> {
    let socket = protocol::rv__claim(stream.inner.state).await.ok_or("socket closed")?;
    let duplex = Arc::try_unwrap(socket).map_err(|_| "TLS requires an idle connection")?;
    let input = duplex.input.into_inner();
    if duplex.secure || !input.pending.is_empty() {
        return Err("TLS requires a fresh plaintext boundary".into());
    }
    let name = rustls::pki_types::ServerName::try_from(hostname)
        .map_err(|_| "invalid TLS server name")?;
    let config = websocket::tls(authority)?;
    let socket = tokio::io::join(input.half, duplex.output.into_inner());
    let tls = deadline(ms, async {
        crate::tls_client::connect(config, name, socket).await
            .map_err(|_| "TLS handshake or certificate verification failed".to_owned())
    }).await?;
    let (reader, writer) = tokio::io::split(tls);
    Ok(Connection {
        p_address: stream.p_address,
        p_peer: stream.p_peer,
        inner: Shared::new(Duplex {
            input: Mutex::new(Input { half: Box::new(reader), pending: Default::default() }),
            output: Mutex::new(Box::new(writer)),
            secure: true,
        }).await,
    })
}

pub(super) async fn rv_read_some(
    stream: Connection,
    size: u64,
    ms: u64,
) -> Result<Option<Arc<[u8]>>, Error> {
    stream
        .inner
        .wait_with(
            ms,
            |socket| async move {
                let mut input = socket.input.lock().await;
                let pending = input.pending.len() as u64;
                if let Some(n) = protocol::rv__tcp_buffered(pending, size).await {
                    return Ok(input.take(n as usize));
                }
                let mut buf = vec![0; size as usize];
                let count = input
                    .half
                    .read(&mut buf)
                    .await
                    .map_err(|e| Error::native("read TCP", e))?;
                Ok(Arc::from(&buf[..count]))
            },
            || Error::failure("read TCP", "closed", "socket closed"),
        )
        .await
}

impl rustv_std::RvAction<(Part,), Result<Arc<[u8]>, String>> for Input {
    async fn rv_invoke(&mut self, (part,): (Part,)) -> Result<Arc<[u8]>, String> {
        match part {
            Part::v_Inspect(count) => {
                self.fill(count).await?;
                Ok(self.pending.iter().take(count as usize).copied().collect())
            }
            Part::v_Take(offset, count) => {
                self.fill(offset + count).await?;
                self.pending.drain(..offset as usize);
                Ok(self.take(count as usize))
            }
        }
    }
}

pub(super) async fn rv_receive(
    stream: Connection,
    framed: bool,
    size: u64,
    ms: u64,
) -> Result<Option<Arc<[u8]>>, String> {
    stream
        .inner
        .wait(ms, |socket| async move {
            let mut input = socket.input.lock().await;
            protocol::rv__tcp_message(framed, size, &mut *input).await
        })
        .await
}

pub(super) async fn rv_transmit(
    stream: Connection,
    prefix: Arc<[u8]>,
    data: Option<Arc<[u8]>>,
    ms: u64,
) -> Result<bool, String> {
    let result = stream
        .inner
        .wait(ms, |socket| async move {
            let mut output = socket.output.lock().await;
            if !prefix.is_empty() {
                output.write_all(&prefix).await.map_err(error)?;
            }
            match data {
                Some(payload) => {
                    output.write_all(&payload).await.map_err(error)?;
                    if socket.secure { output.flush().await.map_err(error)?; }
                    Ok(())
                }
                None => output.shutdown().await.map_err(error),
            }
        })
        .await?;
    Ok(result.is_some())
}

pub(super) async fn rv_bind_datagram(bind: Endpoint) -> Result<DatagramSocket, String> {
    let socket = UdpSocket::bind(address(bind)?).await.map_err(error)?;
    let local = socket.local_addr().map_err(error)?;
    Ok(DatagramSocket {
        p_address: local.to_string(),
        p_port: u64::from(local.port()),
        inner: Shared::new(socket).await,
    })
}

pub(super) async fn rv_send_datagram(
    socket: DatagramSocket,
    peer: Result<Endpoint, String>,
    data: Arc<[u8]>,
    ms: u64,
) -> Result<Option<u64>, String> {
    socket
        .inner
        .wait(ms, |udp| async move {
            let count = udp.send_to(&data, address(peer?)?).await.map_err(error)?;
            Ok(count as u64)
        })
        .await
}

pub(super) async fn rv_read_datagram(
    socket: DatagramSocket,
    size: u64,
    ms: u64,
) -> Result<Option<(String, Arc<[u8]>)>, String> {
    socket
        .inner
        .wait(ms, |udp| async move {
            let mut buffer = vec![0; size as usize];
            let (count, peer) = udp.recv_from(&mut buffer).await.map_err(error)?;
            Ok((peer.to_string(), Arc::from(&buffer[..count])))
        })
        .await
}
