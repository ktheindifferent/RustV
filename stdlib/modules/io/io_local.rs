// SPDX-License-Identifier: GPL-3.0-only
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

pub type TextReader = Arc<Mutex<io::BufReader<std::fs::File>>>;

pub fn rv_open_text_file(path: PathBuf) -> TaskFuture<Result<TextReader, String>> {
    Box::pin(worker(move || {
        let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
        Ok(Arc::new(Mutex::new(io::BufReader::new(file))))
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
        let mut value = String::new();
        reader
            .lock()
            .map_err(|e| e.to_string())?
            .read_to_string(&mut value)
            .map_err(|e| e.to_string())?;
        Ok(value)
    }))
}

pub fn rv_write_text(value: String) -> TaskFuture<Result<(), String>> {
    Box::pin(worker(move || {
        let mut out = io::stdout().lock();
        out.write_all(value.as_bytes())
            .and_then(|_| out.flush())
            .map_err(|e| e.to_string())
    }))
}

#[cfg(unix)]
pub use super::local_socket::*;
#[cfg(windows)]
pub use super::local_socket_windows::*;
#[cfg(not(any(unix, windows)))]
pub use super::local_socket_unavailable::*;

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
