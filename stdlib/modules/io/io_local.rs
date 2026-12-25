// SPDX-License-Identifier: GPL-3.0-only
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

pub type TextReader = Arc<Mutex<io::BufReader<std::fs::File>>>;

pub fn rv_open_text_file(path: PathBuf) -> TaskFuture<Result<TextReader, String>> {
    Box::pin(worker(move || {
        read::rustv::rv_open_text_file(|| {
            stream::open_input(&path, |input| Arc::new(Mutex::new(input)))
        })
    }))
}

pub fn rv_tail_lines(
    reader: TextReader,
    count: u64,
) -> TaskFuture<Result<rustv_std::RvList<String>, String>> {
    Box::pin(worker(move || {
        let mut input = reader.lock().map_err(|e| e.to_string())?;
        read::rustv::rv_tail_lines(count, || {
            stream::read_line(&mut *input).map_err(|e| e.to_string())
        })
        .map(|lines| rustv_std::RvList::new(lines.into_vec()))
    }))
}

pub fn rv_read_remaining(reader: TextReader) -> TaskFuture<Result<String, String>> {
    Box::pin(worker(move || {
        let mut input = reader.lock().map_err(|e| e.to_string())?;
        let mut bytes = Vec::new();
        read::rustv::rv_read_remaining(input.capacity() as u64, |size| {
            let part = match input.fill_buf() {
                Ok(part) => part,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => return Ok(None),
                Err(e) => return Err(e.to_string()),
            };
            let count = part.len().min(size as usize);
            bytes.extend_from_slice(&part[..count]);
            input.consume(count);
            Ok(Some(count as u64))
        })?;
        drop(input);
        String::from_utf8(bytes).map_err(|_| "stream did not contain valid UTF-8".to_owned())
    }))
}

#[cfg(unix)]
pub use super::local_socket::{rv_local_accept, rv_local_connect, rv_local_timeout, *};
#[cfg(windows)]
pub use super::local_socket_windows::{rv_local_accept, rv_local_connect, rv_local_timeout, *};
#[cfg(not(any(unix, windows)))]
pub use super::local_socket_unavailable::{rv_local_accept, rv_local_connect, rv_local_timeout, *};

pub fn rv_read_stdin(limit: u64) -> TaskFuture<Result<Arc<[u8]>, String>> {
    Box::pin(worker(move || {
        let mut bytes = Vec::new();
        let mut input = io::stdin().lock();
        let mut block = [0u8; 16384];
        read::rustv::rv_read_stdin(limit, block.len() as u64, |size| match input.read(&mut block[..size as usize]) {
            Ok(count) => {
                bytes.extend_from_slice(&block[..count]);
                Ok(Some(count as u64))
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => Ok(None),
            Err(e) => Err(e.to_string()),
        })?;
        Ok(Arc::from(bytes))
    }))
}

pub async fn rv_stdout_terminal() -> bool {
    use std::io::IsTerminal;
    io::stdout().is_terminal()
}
pub async fn rv_stderr_terminal() -> bool {
    use std::io::IsTerminal;
    std::io::stderr().is_terminal()
}
