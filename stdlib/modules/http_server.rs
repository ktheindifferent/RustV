// SPDX-License-Identifier: GPL-3.0-only
//! Dropping the serving task also cancels its in-flight connections.
use crate::http_stream::listener as wire;
use std::{future::Future, net::SocketAddr, sync::Arc, time::Duration};
use tokio::{
    net::{TcpListener, TcpStream},
    task::JoinSet,
};

#[allow(
    dead_code,
    unused_parens,
    unused_braces,
    non_camel_case_types,
    non_snake_case
)]
mod application {
    use crate as rustv_modules;
    use rustv_std::prelude::*;
    include!(concat!(env!("RUSTV_CORE_DIR"), "/http.rs"));
}
pub use application::*;
pub type Request = rv_Request;
pub type Reply = rv_Reply;

#[derive(Clone)]
pub struct Listener {
    pub p_address: String,
    socket: Arc<TcpListener>,
    limit: usize,
}

pub async fn rv_listen(address: String, max_bytes: u64) -> Result<Listener, String> {
    let address = address.parse::<SocketAddr>().map_err(|_| {
        "http.listen needs a numeric IP address and port such as 127.0.0.1:8000".to_owned()
    })?;
    let limit = usize::try_from(max_bytes).map_err(|_| "request byte limit too large")?;
    let socket = TcpListener::bind(address)
        .await
        .map_err(|e| e.to_string())?;
    let address = socket.local_addr().map_err(|e| e.to_string())?;
    Ok(Listener {
        p_address: address.to_string(),
        socket: Arc::new(socket),
        limit,
    })
}

async fn dispatch<F, Fut>(
    mut stream: TcpStream,
    limit: usize,
    handler: Arc<F>,
) -> std::io::Result<()>
where
    F: Fn(Request) -> Fut,
    Fut: Future<Output = Result<Reply, String>>,
{
    let input = wire::read(&mut stream, limit as u64, 0).await?;
    let response = match input.request {
        Ok(request) => {
            let request = Request {
                p_method: request.p_method,
                p_path: request.p_path,
                p_query: request.p_query,
                p_body: request.p_body,
                p_fields: request.p_fields,
            };
            // Handler errors are private. Never reflect their text on the socket.
            handler(request).await.map_err(|_| 500)
        }
        Err(status) => Err(status),
    };
    let reply = match response {
        Ok(reply) => reply,
        Err(status) => rv_plain(status, String::new())
            .await
            .map_err(std::io::Error::other)?,
    };
    wire::write(
        &mut stream,
        input.head,
        input.legacy,
        reply.p_status,
        reply.p_media,
        reply.p_fields,
        &reply.p_data,
    )
    .await
}

pub async fn rv_serve<F, Fut>(
    listener: Listener,
    max_connections: u64,
    handler: F,
) -> Result<(), String>
where
    F: Fn(Request) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Result<Reply, String>> + Send + 'static,
{
    let handler = Arc::new(handler);
    let mut active = JoinSet::new();
    let mut remaining = max_connections;
    loop {
        while active.try_join_next().is_some() {}
        if active.len() >= 32 {
            active.join_next().await;
        }
        let (stream, _) = listener.socket.accept().await.map_err(|e| e.to_string())?;
        let handler = handler.clone();
        let limit = listener.limit;
        active.spawn(async move {
            let connection = dispatch(stream, limit, handler);
            let _ = tokio::time::timeout(Duration::from_secs(30), connection).await;
        });
        if remaining > 0 {
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
    while active.join_next().await.is_some() {}
    Ok(())
}
