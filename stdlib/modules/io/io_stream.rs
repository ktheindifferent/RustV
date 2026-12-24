// SPDX-License-Identifier: GPL-3.0-only
//! Shared cursors for byte streams. All OS I/O and locks stay on workers.
//! Stdin already has a process-wide buffer, so never wrap it in a second one.
use super::{handle::Handle, read::rustv};
use crate::error::Error;
use rustv_std::{prelude::TaskFuture, worker};
use std::fs::File;
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::sync::Arc;

const CLOSED: &str = "input already closed";

#[derive(Clone)]
pub struct Reader(Option<Handle<BufReader<File>>>);

impl Reader {
    fn with_file<T>(
        &self,
        f: impl FnOnce(&mut BufReader<File>) -> io::Result<T>,
    ) -> Result<T, String> {
        let file = self
            .0
            .as_ref()
            .ok_or("standard input does not support absolute positioning")?;
        let state = file.state(CLOSED)?;
        let mut reader = state.lock().map_err(|e| e.to_string())?;
        f(reader.as_mut().ok_or(CLOSED)?).map_err(|e| e.to_string())
    }

    pub(crate) fn with_reader<T>(
        &self,
        f: impl FnOnce(&mut dyn BufRead) -> io::Result<T>,
    ) -> Result<T, String> {
        if self.0.is_some() {
            self.with_file(|reader| f(reader))
        } else {
            f(&mut io::stdin().lock()).map_err(|e| e.to_string())
        }
    }
}

pub async fn rv_stdin() -> Reader {
    Reader(None)
}

pub(super) fn open_input<T>(
    path: &std::path::Path,
    wrap: impl FnOnce(BufReader<File>) -> T,
) -> Result<Option<T>, Error> {
    match File::open(path) {
        Ok(file) => Ok(Some(wrap(BufReader::new(file)))),
        Err(e) if e.kind() == io::ErrorKind::Interrupted => Ok(None),
        Err(e) => Err(Error::native("open input", e)),
    }
}

fn buffered(path: &std::path::Path) -> Result<Option<Reader>, Error> {
    open_input(path, |input| Reader(Some(Handle::new(input))))
}

pub fn rv_open(path: PathBuf) -> TaskFuture<Result<Reader, String>> {
    Box::pin(worker(move || rustv::rv_open(|| buffered(&path))))
}

pub fn rv_open_detailed(path: PathBuf) -> TaskFuture<Result<Reader, Error>> {
    Box::pin(worker(move || rustv::rv_open_detailed(|| buffered(&path))))
}

fn chunk(reader: &Reader, size: u64) -> Result<Arc<[u8]>, Error> {
    let read = |input: &mut dyn BufRead| {
        let mut buf = vec![0; size as usize];
        let count = rustv::rv__retry(|| match input.read(&mut buf) {
            Err(e) if e.kind() == io::ErrorKind::Interrupted => Ok(None),
            Err(e) => Err(Error::native("read input", e)),
            Ok(n) => Ok(Some(n as u64)),
        })?;
        Ok(Arc::from(&buf[..count as usize]))
    };
    if let Some(handle) = &reader.0 {
        let closed = |message| Error::failure("read input", "closed", message);
        let state = handle.state(CLOSED).map_err(closed)?;
        let mut guard = state.lock().map_err(|e| closed(e.to_string()))?;
        read(guard.as_mut().ok_or_else(|| closed(CLOSED.to_owned()))?)
    } else {
        read(&mut io::stdin().lock())
    }
}

pub fn rv_read_chunk(reader: Reader, size: u64) -> TaskFuture<Result<Arc<[u8]>, String>> {
    Box::pin(worker(move || {
        rustv::rv_read_chunk(size, |n| chunk(&reader, n))
    }))
}

pub fn rv_read_chunk_detailed(reader: Reader, size: u64) -> TaskFuture<Result<Arc<[u8]>, Error>> {
    Box::pin(worker(move || {
        rustv::rv_read_chunk_detailed(size, |n| chunk(&reader, n))
    }))
}

fn block(reader: &Reader, size: u64, exact: bool) -> Result<Arc<[u8]>, String> {
    reader.with_reader(|input| {
        let mut data = Vec::new();
        if exact {
            data.resize(size as usize, 0);
            input.read_exact(&mut data)?;
        } else {
            input.take(size).read_to_end(&mut data)?;
        }
        Ok(data.into())
    })
}

pub fn rv_read_up_to(reader: Reader, size: u64) -> TaskFuture<Result<Arc<[u8]>, String>> {
    Box::pin(worker(move || {
        rustv::rv_read_up_to(size, |n, exact| block(&reader, n, exact))
    }))
}

pub fn rv_read_exact(reader: Reader, size: u64) -> TaskFuture<Result<Arc<[u8]>, String>> {
    Box::pin(worker(move || {
        rustv::rv_read_exact(size, |n, exact| block(&reader, n, exact))
    }))
}

fn position(reader: Reader, target: SeekFrom) -> TaskFuture<Result<u64, String>> {
    Box::pin(worker(move || reader.with_file(|input| input.seek(target))))
}

pub fn rv_seek(reader: Reader, offset: u64) -> TaskFuture<Result<u64, String>> {
    position(reader, SeekFrom::Start(offset))
}

pub fn rv_seek_tail(reader: Reader, length: u64) -> TaskFuture<Result<u64, String>> {
    Box::pin(worker(move || {
        rustv::rv_seek_tail(length, |offset| {
            reader.with_file(|cursor| cursor.seek(SeekFrom::End(offset)))
        })
    }))
}

pub fn rv_skip(reader: Reader, length: u64) -> TaskFuture<Result<u64, String>> {
    Box::pin(worker(move || {
        let distance = rustv::rv__distance(reader.0.is_none(), length)?;
        let consume = |input: &mut dyn BufRead, count: u64| {
            io::copy(&mut input.take(count), &mut io::sink())
                .map(Some)
                .map_err(|e| e.to_string())
        };
        let Some(handle) = &reader.0 else {
            return rustv::rv_skip(distance, length, |_, n| consume(&mut io::stdin().lock(), n));
        };
        let state = handle.state(CLOSED)?;
        let mut guard = state.lock().map_err(|e| e.to_string())?;
        let file = guard.as_mut().ok_or(CLOSED)?;
        rustv::rv_skip(distance, length, |offset, count| {
            let Some(offset) = offset else {
                return consume(file, count);
            };
            match file.seek(SeekFrom::Current(offset)) {
                Ok(_) => Ok(Some(count)),
                Err(e) if e.kind() == io::ErrorKind::NotSeekable => Ok(None),
                Err(e) => Err(e.to_string()),
            }
        })
    }))
}

pub fn rv_read_all(reader: Reader, limit: u64) -> TaskFuture<Result<Arc<[u8]>, String>> {
    Box::pin(worker(move || {
        let mut bytes = Vec::new();
        rustv::rv_read_all(limit, |budget| {
            reader.with_reader(|input| input.take(budget).read_to_end(&mut bytes).map(|n| n as u64))
        })?;
        Ok(bytes.into())
    }))
}

fn suffix(data: &[u8]) -> rustv::rv__Suffix {
    let mut iter = data.iter().rev().copied();
    rustv::rv__Suffix {
        p_count: data.len() as u64,
        p_last: iter.next().unwrap_or_default().into(),
        p_prior: iter.next().unwrap_or_default().into(),
    }
}

pub(super) fn read_line(input: &mut dyn BufRead) -> io::Result<Option<String>> {
    let mut line = String::new();
    input.read_line(&mut line)?;
    Ok(rustv::rv_next_line(suffix(line.as_bytes())).map(|count| {
        line.truncate(count as usize);
        line
    }))
}

pub fn rv_next_line(reader: Reader) -> TaskFuture<Result<Option<String>, String>> {
    Box::pin(worker(move || reader.with_reader(read_line)))
}

pub async fn rv_stdin_terminal() -> bool {
    use std::io::IsTerminal;
    io::stdin().is_terminal()
}

pub fn rv_close(reader: Reader) -> TaskFuture<Result<(), String>> {
    Box::pin(worker(move || {
        rustv::rv_close(reader.0.is_none(), || {
            reader.0.as_ref().expect("file input").take()?;
            Ok(())
        })
    }))
}

pub async fn rv_with_reader<T>(
    file: PathBuf,
    body: impl AsyncFnOnce(Reader) -> Result<T, String>,
) -> Result<T, String> {
    let mut call = super::handle::Loan {
        run: Some(body),
        result: None,
        lend: |owner: Reader, lifetime| {
            Reader(owner.0.as_ref().map(|state| state.scoped(lifetime)))
        },
    };
    super::pipelines::rv_with_reader(file, &mut call).await?;
    Ok(call.result.expect("successful reader callback"))
}

pub fn rv_tell(reader: Reader) -> TaskFuture<Result<u64, String>> {
    Box::pin(worker(move || {
        rustv::rv_tell(reader.0.is_none(), || {
            reader.with_file(|input| input.stream_position())
        })
    }))
}

fn single(reader: Reader, consume: bool) -> TaskFuture<Result<Option<u64>, String>> {
    Box::pin(worker(move || {
        reader.with_reader(|input| {
            let first = input.fill_buf()?.first().map_or(256, |&byte| byte as u64);
            Ok(if consume {
                rustv::rv_read_byte(first, || input.consume(1))
            } else {
                rustv::rv_peek_byte(first)
            })
        })
    }))
}

pub fn rv_peek_byte(reader: Reader) -> TaskFuture<Result<Option<u64>, String>> {
    single(reader, false)
}

pub fn rv_read_byte(reader: Reader) -> TaskFuture<Result<Option<u64>, String>> {
    single(reader, true)
}

fn bounded_record(
    input: &mut dyn BufRead,
    delimiter: u8,
    limit: usize,
    line: bool,
    recover: bool,
) -> io::Result<Option<Vec<u8>>> {
    let mut data = Vec::new();
    let length = rustv::rv__record(delimiter.into(), limit as u64, line, recover, |budget| {
        match budget {
            Some(n) => input.take(n).read_until(delimiter, &mut data),
            None => input.skip_until(delimiter),
        }
        .map_err(|e| e.to_string())?;
        Ok(suffix(&data))
    })
    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    Ok(length.map(|count| {
        data.truncate(count as usize);
        data
    }))
}

pub(crate) fn bounded_line(
    input: &mut dyn BufRead,
    limit: usize,
    recover: bool,
) -> io::Result<Option<String>> {
    bounded_record(input, b'\n', limit, true, recover)?
        .map(String::from_utf8)
        .transpose()
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

pub fn rv_next_line_bounded(
    reader: Reader,
    max_bytes: u64,
) -> TaskFuture<Result<Option<String>, String>> {
    Box::pin(worker(move || {
        rustv::rv_next_line_bounded(max_bytes, |limit| {
            reader.with_reader(|input| bounded_line(input, limit as usize, true))
        })
    }))
}

pub fn rv_read_until(
    reader: Reader,
    delimiter: u64,
    max_bytes: u64,
) -> TaskFuture<Result<Option<Arc<[u8]>>, String>> {
    Box::pin(worker(move || {
        rustv::rv_read_until(delimiter, max_bytes, |byte, limit| {
            reader.with_reader(|input| {
                Ok(bounded_record(input, byte, limit as usize, false, true)?.map(Arc::from))
            })
        })
    }))
}
