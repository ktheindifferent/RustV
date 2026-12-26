// SPDX-License-Identifier: GPL-3.0-only
//! The worker holds the directory lock through the RustV transaction.
#[cfg(unix)]
use super::private_state::data_home;
use super::private_state::{directory, lockfile, publish, read_regular};
use crate::json_scan::rustv as json;
use rustv_std::{prelude::TaskFuture, worker, RvList, RvMap};
#[cfg(unix)]
use std::fs::File;
use std::{
    io,
    path::{Path, PathBuf},
};

include!(concat!(env!("RUSTV_CORE_DIR"), "/vault.rs"));
use rustv::rv__Secrets as Secrets;

mod host {
    use super::*;

    pub(super) fn rv_locked<T>(
        dir: PathBuf,
        operation: impl Fn(Secrets) -> Result<(T, Option<Secrets>), String>,
    ) -> Result<T, String> {
        transaction(&dir, operation).map_err(|e| e.to_string())
    }
}

#[cfg(unix)]
fn key(create: bool) -> io::Result<[u8; 32]> {
    let root = data_home()?.join("rustv/vault");
    directory(&root)?;
    let path = root.join("master.key");
    match read_regular(&path, 32) {
        Ok(bytes) => bytes
            .try_into()
            .map_err(|_| io::Error::other("invalid vault key")),
        Err(e) if e.kind() == io::ErrorKind::NotFound && create => {
            let mut bytes = [0; 32];
            aws_lc_rs::rand::fill(&mut bytes)
                .map_err(|_| io::Error::other("random source unavailable"))?;
            let mut file = rustv_temp::NamedFile::new_in(&root)?;
            crate::io::write_buffer(&mut file, &bytes)?;
            file.as_file().sync_all()?;
            match file.persist_noclobber(&path) {
                Ok(_) => {
                    File::open(root)?.sync_all()?;
                    Ok(bytes)
                }
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => key(false),
                Err(e) => Err(e),
            }
        }
        Err(e) => Err(e),
    }
}

#[cfg(unix)]
type Master = [u8; 32];
#[cfg(windows)]
type Master = ();

#[cfg(unix)]
fn restore(path: &Path) -> io::Result<Option<(Vec<u8>, Master)>> {
    let data = match read_regular(path, rustv::rv__sealed_limit() as usize) {
        Ok(data) => data,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    let (nonce, sealed) = rustv::rv__split(data.into()).map_err(io::Error::other)?;
    let master = key(false)?;
    let plain = crate::crypto::open_bytes(&master, &nonce, sealed.to_vec(), &rustv::rv__magic())
        .map_err(|_| io::Error::other("vault authentication failed"))?;
    Ok(Some((plain, master)))
}

#[cfg(unix)]
fn persist(path: &Path, data: Vec<u8>, master: Option<Master>) -> io::Result<()> {
    let key = match master {
        Some(k) => k,
        None => key(true)?,
    };
    let (nonce, sealed) =
        crate::crypto::seal_bytes(&key, data, &rustv::rv__magic()).map_err(io::Error::other)?;
    let frame = rustv::rv__join(nonce.into(), sealed.into()).map_err(io::Error::other)?;
    publish(path, &frame)
}

#[cfg(windows)]
fn restore(path: &Path) -> io::Result<Option<(Vec<u8>, Master)>> {
    match read_regular(path, rustv::rv__budget() as usize + 65_536) {
        Ok(data) => super::windows_private::protect(&data, false).map(|bytes| Some((bytes, ()))),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

#[cfg(windows)]
fn persist(path: &Path, data: Vec<u8>, _: Option<Master>) -> io::Result<()> {
    publish(path, &super::windows_private::protect(&data, true)?)
}

fn transaction<T>(
    dir: &Path,
    operation: impl FnOnce(Secrets) -> Result<(T, Option<Secrets>), String>,
) -> io::Result<T> {
    directory(dir)?;
    let lock = lockfile(dir.join("vault.lock"))?;
    lock.lock()?;
    let path = dir.join("entries");
    let (store, master) = match restore(&path)? {
        Some((bytes, key)) => {
            if bytes.len() as u64 > rustv::rv__budget() {
                return Err(io::Error::other("vault size limit exceeded"));
            }
            let values = json::rv__vault_decode(bytes.into())
                .map_err(|_| io::Error::other("invalid vault contents"))?;
            (Secrets::from(values.into_map()), Some(key))
        }
        None => (Secrets::new(), None),
    };
    let (result, next) = operation(store).map_err(io::Error::other)?;
    if let Some(entries) = next {
        let plain =
            json::rv__vault_encode(json::RvMap::from(entries.into_map()), rustv::rv__budget())
                .map_err(io::Error::other)?;
        persist(&path, plain.into_bytes(), master)?;
    }
    Ok(result)
}

pub fn rv_merge(dir: PathBuf, entries: RvMap<String, String>) -> TaskFuture<Result<u64, String>> {
    Box::pin(worker(move || {
        rustv::rv_merge(dir, Secrets::from(entries.into_map()))
    }))
}

pub fn rv_set(dir: PathBuf, name: String, value: String) -> TaskFuture<Result<(), String>> {
    Box::pin(worker(move || rustv::rv_set(dir, name, value)))
}

pub fn rv_get(dir: PathBuf, name: String) -> TaskFuture<Result<Option<String>, String>> {
    Box::pin(worker(move || rustv::rv_get(dir, name)))
}

pub fn rv_names(dir: PathBuf) -> TaskFuture<Result<RvList<String>, String>> {
    Box::pin(worker(move || {
        rustv::rv_names(dir).map(|names| RvList::from_shared(names.into_shared()))
    }))
}

pub fn rv_delete(dir: PathBuf, name: String) -> TaskFuture<Result<bool, String>> {
    Box::pin(worker(move || rustv::rv_delete(dir, name)))
}
