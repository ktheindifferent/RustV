// SPDX-License-Identifier: GPL-3.0-only
//! Dropping the serving task also cancels its in-flight connections.
use crate::http_listener as wire;
use std::{future::Future, sync::Arc, time::Duration};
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
    let (address, limit) = application::rv_listen(
        address, max_bytes, usize::MAX as u64, crate::net::bind_address,
    ).await?;
    let limit = limit as usize;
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
    let request = input.request.map(|request| Request {
        p_method: request.p_method,
        p_path: request.p_path,
        p_query: request.p_query,
        p_body: request.p_body,
        p_fields: request.p_fields,
    });
    let response = application::rv__dispatch(match request {
        Ok(item) => Ok(handler(item).await),
        Err(status) => Err(status),
    }).await;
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

use application::rv__ServeStep as ServeStep;

struct Serving<F> {
    listener: Listener,
    handler: Arc<F>,
    active: JoinSet<()>,
}

impl<F, Fut> rustv_std::RvAction<(ServeStep,), Result<u64, String>> for Serving<F>
where
    F: Fn(Request) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Result<Reply, String>> + Send + 'static,
{
    async fn rv_invoke(&mut self, (step,): (ServeStep,)) -> Result<u64, String> {
        match step {
            ServeStep::v_Reap => while self.active.try_join_next().is_some() {},
            ServeStep::v_Join => { self.active.join_next().await; }
            ServeStep::v_Accept(ms) => {
                let (stream, _) = self.listener.socket.accept().await.map_err(|e| e.to_string())?;
                let handler = self.handler.clone();
                let limit = self.listener.limit;
                self.active.spawn(async move {
                    let connection = dispatch(stream, limit, handler);
                    let _ = tokio::time::timeout(Duration::from_millis(ms), connection).await;
                });
            }
        }
        Ok(self.active.len() as u64)
    }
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
    let mut serving = Serving { listener, handler: Arc::new(handler), active: JoinSet::new() };
    application::rv_serve(max_connections, &mut serving).await
}
