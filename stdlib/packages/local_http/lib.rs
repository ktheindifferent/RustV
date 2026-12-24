// SPDX-License-Identifier: GPL-3.0-only
#![forbid(unsafe_code)]
//! Read-only HTTP/1 for local applications. Share the RustV request
//! decoder and response writer with the native server.
use rustv_modules::http_stream::listener as wire;
use rustv_std::prelude::TaskFuture;
use std::{
    net::Ipv4Addr,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::{
    net::{TcpListener, TcpStream},
    sync::{mpsc, oneshot, Mutex as AsyncMutex},
    task::{JoinHandle, JoinSet},
    time::timeout,
};

#[allow(unused, nonstandard_style)]
mod policy {
    include!(concat!(env!("RUSTV_CORE_DIR"), "/local_page.rs"));
}

#[cfg(test)]
mod tests;

const MAX_CONNECTIONS: usize = 32;
#[cfg(test)]
const MAX_BYTES: usize = 16 * 1024 * 1024;
const CONNECTION_TIME: Duration = Duration::from_secs(15);

#[derive(Clone)]
pub struct Page {
    status: u64,
    content_type: String,
    body: Arc<str>,
}

/// A prepared response is cheap to clone across RustV calls.
pub fn page(status: u64, kind: String, body: String) -> Result<Page, String> {
    let content_type = policy::rv__page_type(status, kind, body.len() as u64)?;
    Ok(Page { status, content_type, body: body.into() })
}

fn plain(status: u64, body: &str) -> Page {
    Page {
        status,
        content_type: "text/plain; charset=utf-8".into(),
        body: body.into(),
    }
}


#[derive(Clone)]
pub struct Request {
    pub p_method: String,
    pub p_path: String,
    pub p_query: String,
    send: Arc<Mutex<Option<oneshot::Sender<Page>>>>,
}

pub fn reply(request: Request, page: Page) -> Result<(), String> {
    let sender = request
        .send
        .lock()
        .map_err(|_| "reply lock failed")?
        .take()
        .ok_or("request already answered")?;
    sender.send(page).map_err(|_| "connection closed".into())
}

async fn dispatch(
    input: Result<rustv_modules::http_stream::Request, u64>,
    queue: mpsc::Sender<Request>,
) -> Page {
    let req = match input {
        Ok(req) => req,
        Err(status) => {
            let (code, message) = policy::rv__page_failure(status);
            return plain(code, &message);
        }
    };
    let (tx, rx) = oneshot::channel();
    let request = Request {
        p_method: req.p_method,
        p_path: req.p_path,
        p_query: req.p_query,
        send: Arc::new(Mutex::new(Some(tx))),
    };
    if queue.try_send(request).is_err() {
        return plain(503, "busy");
    }
    rx.await.unwrap_or_else(|_| plain(503, "unavailable"))
}

async fn connection(mut stream: TcpStream, port: u16, queue: mpsc::Sender<Request>) {
    let connection = async {
        let input = wire::read(&mut stream, 0, port).await?;
        let page = dispatch(input.request, queue).await;
        let fields = policy::rv__page_headers(page.status).into_vec();
        wire::write(
            &mut stream,
            input.head,
            input.legacy,
            page.status,
            page.content_type,
            rustv_std::RvList::from_vec(fields),
            page.body.as_bytes(),
        )
        .await
    };
    let _ = timeout(CONNECTION_TIME, connection).await;
}

async fn serve(
    listener: TcpListener,
    port: u16,
    queue: mpsc::Sender<Request>,
    mut stop: oneshot::Receiver<()>,
) -> Result<(), String> {
    let mut active = JoinSet::new();
    loop {
        tokio::select! {
            biased;
            _ = &mut stop => break,
            _ = active.join_next(), if !active.is_empty() => (),
            result = listener.accept(), if active.len() < MAX_CONNECTIONS => {
                let (stream, _) = result.map_err(|e| e.to_string())?;
                active.spawn(connection(stream, port, queue.clone()));
            }
        }
    }
    drop(listener);
    drop(queue);
    // Finish replies already handed to Hyper. A client that never sent
    // headers cannot hold shutdown open past the grace period.
    let _ = timeout(Duration::from_secs(2), async {
        while active.join_next().await.is_some() {}
    })
    .await;
    Ok(())
}

struct Worker {
    stop: oneshot::Sender<()>,
    task: JoinHandle<Result<(), String>>,
}

struct State {
    requests: AsyncMutex<mpsc::Receiver<Request>>,
    shutdown: AsyncMutex<Option<Worker>>,
}

#[derive(Clone)]
pub struct Listener {
    pub p_port: u64,
    state: Arc<State>,
}

/// Pass zero to let the OS pick an available loopback port.
pub fn listen(port: u64) -> TaskFuture<Result<Listener, String>> {
    Box::pin(async move {
        let port = u16::try_from(port).map_err(|_| "port out of range")?;
        let socket = TcpListener::bind((Ipv4Addr::LOCALHOST, port))
            .await
            .map_err(|e| e.to_string())?;
        let port = socket.local_addr().map_err(|e| e.to_string())?.port();
        let (queue, requests) = mpsc::channel(MAX_CONNECTIONS);
        let (tx, rx) = oneshot::channel();
        let task = tokio::spawn(serve(socket, port, queue, rx));
        Ok(Listener {
            p_port: port.into(),
            state: Arc::new(State {
                requests: AsyncMutex::new(requests),
                shutdown: AsyncMutex::new(Some(Worker { stop: tx, task })),
            }),
        })
    })
}

pub fn next(listener: Listener, milliseconds: u64) -> TaskFuture<Result<Option<Request>, String>> {
    Box::pin(async move {
        let receive = async {
            let mut queue = listener.state.requests.lock().await;
            loop {
                let request = queue.recv().await.ok_or("listener closed")?;
                let open = request
                    .send
                    .lock()
                    .map_err(|_| "reply lock failed")?
                    .as_ref()
                    .is_some_and(|s| !s.is_closed());
                if open {
                    return Ok(Some(request));
                }
            }
        };
        if milliseconds == 0 {
            return receive.await;
        }
        if milliseconds > 86_400_000 {
            return Err("timeout exceeds one day".into());
        }
        timeout(Duration::from_millis(milliseconds), receive)
            .await
            .unwrap_or(Ok(None))
    })
}

pub fn shutdown(listener: Listener) -> TaskFuture<Result<(), String>> {
    Box::pin(async move {
        let mut state = listener.state.shutdown.lock().await;
        if let Some(worker) = state.take() {
            let _ = worker.stop.send(());
            worker.task.await.map_err(|e| e.to_string())??;
        }
        Ok(())
    })
}
