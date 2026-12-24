// SPDX-License-Identifier: GPL-3.0-only
//! Bounded file and thread adapters. Workers return subtrees in separate
//! mailboxes so concurrent callers can each commit in file order.
use super::super::io::Reader;
use super::{engine, engine::native::View, Blake3};
use rustv_std::{prelude::TaskFuture, worker};
use std::collections::VecDeque;
use std::fs::File;
use std::io::{self, Read};
use std::path::PathBuf;
use std::sync::{mpsc, Arc, Mutex};
use std::thread;

fn read_more(mut state: engine::rv_Blake3, mut input: impl Read) -> io::Result<Blake3> {
    let mut page = vec![0; engine::rv__b3_batch() as usize];
    loop {
        match input.read(&mut page) {
            Ok(0) => return Ok(Blake3(Arc::new(state))),
            Ok(n) => state = engine::rv__b3_feed(state, View::Read(&page[..n])),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
}

pub fn rv_read(state: Blake3, stream: Reader) -> TaskFuture<Result<Blake3, String>> {
    Box::pin(worker(move || {
        stream.with_reader(|input| read_more(Arc::unwrap_or_clone(state.0), input))
    }))
}

type Done = (engine::rv__B3Branch, Vec<u8>);

struct Work {
    job: engine::rv__B3Job,
    page: Vec<u8>,
    reply: mpsc::Sender<Done>,
}

struct Workers {
    send: Option<mpsc::SyncSender<Work>>,
    handles: Vec<thread::JoinHandle<()>>,
}

impl Drop for Workers {
    fn drop(&mut self) {
        // Also runs on partial startup. Close the queue before joining.
        self.send.take();
        for handle in self.handles.drain(..) {
            let _ = handle.join();
        }
    }
}

#[derive(Clone)]
pub struct Pool(Arc<Workers>);

fn start(threads: u64) -> Result<Pool, String> {
    let limit = if usize::BITS >= 64 { 65535 } else { 255 };
    if threads > limit {
        return Err(format!("thread count exceeds {limit}"));
    }
    let n = if threads == 0 {
        thread::available_parallelism().map_or(1, usize::from)
    } else {
        threads as usize
    };
    let (send, receive) = mpsc::sync_channel::<Work>(n);
    let receive = Arc::new(Mutex::new(receive));
    let mut pool = Workers {
        send: Some(send),
        handles: Vec::new(),
    };
    for _ in 0..n {
        let inbox = Arc::clone(&receive);
        let handle = thread::Builder::new()
            .name("rustv-hash".into())
            .spawn(move || loop {
                let next = inbox.lock().unwrap_or_else(|e| e.into_inner()).recv();
                let Ok(work) = next else { break };
                let branch = engine::rv__b3_worker(work.job, View::Read(&work.page));
                let _ = work.reply.send((branch, work.page));
            })
            .map_err(|e| e.to_string())?;
        pool.handles.push(handle);
    }
    Ok(Pool(Arc::new(pool)))
}

pub fn rv_pool(threads: u64) -> TaskFuture<Result<Pool, String>> {
    Box::pin(worker(move || start(threads)))
}

fn stopped() -> io::Error {
    io::Error::other("hash worker stopped")
}

fn parallel(mut state: engine::rv_Blake3, mut file: File, pool: &Workers) -> io::Result<Blake3> {
    let batch = engine::rv__b3_batch();
    let prefix = engine::rv__b3_prefix(state.clone());
    let batches = file.metadata()?.len().saturating_sub(prefix + 1) / batch;
    if batches == 0 {
        return read_more(state, file);
    }
    let page_size = batch as usize;
    if prefix != 0 {
        let mut head = vec![0; prefix as usize];
        file.read_exact(&mut head)?;
        state = engine::rv__b3_feed(state, View::Read(&head));
    }
    state = engine::rv__b3_begin(state);
    let mut pending = VecDeque::<mpsc::Receiver<Done>>::new();
    let send = pool.send.as_ref().ok_or_else(stopped)?;
    for _ in 0..batches {
        let mut page = if pending.len() == pool.handles.len() {
            let oldest = pending.pop_front().ok_or_else(stopped)?;
            let (branch, page) = oldest.recv().map_err(|_| stopped())?;
            state = engine::rv__b3_join(state, branch);
            page
        } else {
            vec![0; page_size]
        };
        file.read_exact(&mut page)?;
        let job = engine::rv__b3_job(state.clone(), pending.len() as u64);
        let (reply, result) = mpsc::channel();
        send.send(Work { job, page, reply })
            .map_err(|_| stopped())?;
        pending.push_back(result);
    }
    for result in pending {
        let (branch, _) = result.recv().map_err(|_| stopped())?;
        state = engine::rv__b3_join(state, branch);
    }

    // A concurrent truncation must never finalize an empty phantom leaf.
    let mut tail = [0];
    file.read_exact(&mut tail)?;
    read_more(engine::rv__b3_feed(state, View::Read(&tail)), file)
}

pub fn rv_mapped(state: Blake3, path: PathBuf, pool: Pool) -> TaskFuture<Result<Blake3, String>> {
    Box::pin(worker(move || {
        File::open(path)
            .and_then(|file| parallel(Arc::unwrap_or_clone(state.0), file, &pool.0))
            .map_err(|e| e.to_string())
    }))
}
