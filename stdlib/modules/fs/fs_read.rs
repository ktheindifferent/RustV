// SPDX-License-Identifier: GPL-3.0-only
//! Keep the open file, vector and native errors local to the worker.
//! RustV controls the read limits, regular-file checks and decoding order.

use super::error::Error;
use crate::native_core::rustv::__rustv_prelude;
use rustv_std::{prelude::TaskFuture, worker};
use std::{
    cell::Cell,
    fs::File,
    io::Read,
    path::{Path, PathBuf},
    sync::Arc,
};

mod rustv_modules {
    pub(crate) use crate::error;
    pub(crate) use crate::native_core::rustv::rustv_modules::bytes;
}

mod host {
    use super::Error;

    pub(super) fn rv_limit_issue(message: String) -> Error {
        Error::failure("read file", "limit_exceeded", message)
    }

    pub(super) fn rv_plain(issue: Error) -> String {
        issue.plain()
    }
}

include!(concat!(env!("RUSTV_CORE_DIR"), "/fs_read.rs"));

pub(super) fn regular_reader(path: &Path) -> Result<File, String> {
    let regular = std::fs::symlink_metadata(path)
        .map_err(|e| e.to_string())?
        .is_file();
    let mut result = None;
    rustv::rv__regular(regular, || {
        let mut options = File::options();
        options.read(true);
        #[cfg(target_os = "linux")]
        {
            use rustix::fs::OFlags;
            use std::os::unix::fs::OpenOptionsExt;
            options.custom_flags((OFlags::NOFOLLOW | OFlags::NONBLOCK).bits() as i32);
        }
        let file = options.open(path).map_err(|e| e.to_string())?;
        let is_file = file.metadata().map_err(|e| e.to_string())?.is_file();
        result = Some(file);
        Ok(is_file)
    })?;
    Ok(result.expect("regular file opened"))
}

fn receive(file: impl Read, limit: u64, output: &mut Vec<u8>) -> Result<u64, Error> {
    file.take(limit)
        .read_to_end(output)
        .map(|count| count as u64)
        .map_err(|e| Error::native("read file", e))
}

pub(super) fn read_limited(file: impl Read, maximum: u64) -> Result<Arc<[u8]>, String> {
    read_limited_vec(file, maximum).map(Arc::from)
}

pub(super) fn read_limited_vec(mut file: impl Read, maximum: u64) -> Result<Vec<u8>, String> {
    let mut data = Vec::new();
    rustv::rv_read_bounded(maximum, |limit| receive(&mut file, limit, &mut data))?;
    Ok(data)
}

fn ordinary(path: &Path, limit: u64, output: &mut Vec<u8>) -> Result<u64, Error> {
    let file = File::open(path).map_err(|e| Error::native("open file", e))?;
    receive(file, limit, output)
}

pub fn rv_read_bounded_detailed(
    path: PathBuf,
    maximum: u64,
) -> TaskFuture<Result<Arc<[u8]>, Error>> {
    Box::pin(worker(move || {
        let mut data = Vec::new();
        rustv::rv_read_bounded_detailed(maximum, |limit| ordinary(&path, limit, &mut data))?;
        Ok(data.into())
    }))
}

pub fn rv_read_bounded(path: PathBuf, maximum: u64) -> TaskFuture<Result<Arc<[u8]>, String>> {
    Box::pin(worker(move || {
        let mut data = Vec::new();
        rustv::rv_read_bounded(maximum, |limit| ordinary(&path, limit, &mut data))?;
        Ok(data.into())
    }))
}

pub fn rv_read_regular_bounded(
    path: PathBuf,
    maximum: u64,
) -> TaskFuture<Result<Arc<[u8]>, String>> {
    Box::pin(worker(move || {
        let mut data = Vec::new();
        rustv::rv_read_regular_bounded(maximum, |limit| {
            receive(regular_reader(&path)?, limit, &mut data).map_err(Error::plain)
        })?;
        Ok(data.into())
    }))
}

pub fn rv_read_text_bounded(path: PathBuf, maximum: u64) -> TaskFuture<Result<String, String>> {
    Box::pin(worker(move || {
        let bytes = Cell::new(Vec::new());
        rustv::rv_read_text_bounded(
            maximum,
            |limit| {
                let mut data = Vec::new();
                let count =
                    receive(regular_reader(&path)?, limit, &mut data).map_err(Error::plain)?;
                bytes.set(data);
                Ok(count)
            },
            || String::from_utf8(bytes.take()).map_err(|e| e.to_string()),
        )
    }))
}
