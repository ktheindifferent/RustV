// SPDX-License-Identifier: GPL-3.0-only
//! WAV files are processed on the blocking executor.
use rustv_std::{prelude::TaskFuture, worker, RvList};
use std::path::PathBuf;
use std::sync::Arc;

mod host {
    use std::fs::File;
    use std::io::{self, BufReader, Read};
    use std::path::PathBuf;
    use std::sync::{Arc, Mutex};

    pub(crate) type Reader = Arc<Mutex<BufReader<File>>>;
    const SHORT: &str = "Failed to read enough bytes.";

    pub(super) fn rv_source(path: PathBuf) -> Result<Reader, String> {
        let file = File::open(path).map_err(|e| e.to_string())?;
        Ok(Arc::new(Mutex::new(BufReader::new(file))))
    }

    pub(super) fn rv_read(file: Reader, size: u64) -> Result<Arc<[u8]>, String> {
        let mut data = vec![0; size as usize];
        let mut input = file.lock().map_err(|e| e.to_string())?;
        input.read_exact(&mut data).map_err(|e| match e.kind() {
            io::ErrorKind::UnexpectedEof => SHORT.to_owned(),
            _ => e.to_string(),
        })?;
        Ok(data.into())
    }

    pub(super) fn rv_skip(file: Reader, size: u64) -> Result<(), String> {
        let mut input = file.lock().map_err(|e| e.to_string())?;
        let mut part = input.by_ref().take(size);
        match io::copy(&mut part, &mut io::sink()) {
            Ok(n) if n == size => Ok(()),
            Ok(_) => Err(SHORT.to_owned()),
            Err(e) => Err(e.to_string()),
        }
    }

    pub(super) fn rv_zeroes(size: u64) -> Arc<[u8]> {
        vec![0; size as usize].into()
    }
}

include!(concat!(env!("RUSTV_CORE_DIR"), "/wav.rs"));

pub fn rv_encode_pcm16(
    rate: u64,
    channels: u64,
    samples: RvList<f32>,
) -> TaskFuture<Result<Arc<[u8]>, String>> {
    Box::pin(worker(move || {
        rustv::rv_encode_pcm16(rate, channels, rustv::RvList::new(samples.into_vec()))
    }))
}

pub type Info = rustv::rv_Info;

pub fn rv_info(path: PathBuf) -> TaskFuture<Result<Info, String>> {
    Box::pin(worker(move || rustv::rv_info(path)))
}

pub fn rv_read_pcm16(path: PathBuf) -> TaskFuture<Result<RvList<f32>, String>> {
    Box::pin(worker(move || {
        rustv::rv_read_pcm16(path).map(|samples| RvList::new(samples.into_vec()))
    }))
}
