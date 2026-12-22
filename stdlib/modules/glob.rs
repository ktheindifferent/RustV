// SPDX-License-Identifier: GPL-3.0-only
//! The worker owns filesystem access. RustV parses patterns, orders the
//! search and moves the shared cursor by one result at a time.
use rustv_std::{prelude::TaskFuture, worker};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

mod host {
    use super::rustv::{rv_Entry, RvList};
    use std::fs;
    use std::path::{Component, Path, PathBuf, Prefix};

    pub(super) fn scalars(text: &str) -> RvList<u64> {
        RvList::from_vec(text.chars().map(u64::from).collect())
    }

    // Leave the rest of the pattern untouched. Path::components would
    // normalize explicit dots and repeated separators in the search.
    pub(super) fn root(pattern: &str) -> (PathBuf, u64, bool) {
        let mut bytes = 0;
        let path = Path::new(pattern);
        if let Some(Component::Prefix(prefix)) = path.components().next() {
            if prefix.kind().is_verbatim() && !matches!(prefix.kind(), Prefix::VerbatimDisk(_)) {
                return (PathBuf::new(), 0, false);
            }
            bytes = prefix.as_os_str().len();
        }
        if path.has_root() && pattern[bytes..].starts_with(std::path::is_separator) {
            bytes += 1;
        }
        if bytes == 0 {
            (PathBuf::from("."), 0, true)
        } else {
            let root = &pattern[..bytes];
            (PathBuf::from(root), root.chars().count() as u64, true)
        }
    }

    pub(super) fn rv_joined(folder: PathBuf, leaf: String, keep_dot: bool) -> PathBuf {
        if !keep_dot && folder == Path::new(".") {
            PathBuf::from(leaf)
        } else {
            folder.join(leaf)
        }
    }

    pub(super) fn rv_status(name: PathBuf) -> (bool, bool) {
        match fs::metadata(&name) {
            Ok(info) => (true, info.is_dir()),
            Err(_) => (fs::symlink_metadata(name).is_ok(), false),
        }
    }

    pub(super) fn rv_basename(name: PathBuf) -> Option<RvList<u64>> {
        name.file_name()?.to_str().map(scalars)
    }

    pub(super) fn rv_children(folder: PathBuf) -> Result<RvList<rv_Entry>, String> {
        let error = |e| {
            format!(
                "attempting to read `{}` resulted in an error: {e}",
                folder.display()
            )
        };
        let here = folder == Path::new(".");
        let mut entries = Vec::new();
        for entry in fs::read_dir(&folder).map_err(error)? {
            let entry = entry.map_err(error)?;
            let name = if here {
                PathBuf::from(entry.file_name())
            } else {
                entry.path()
            };
            let directory = match entry.file_type() {
                Ok(kind) if !kind.is_symlink() => kind.is_dir(),
                _ => name.is_dir(),
            };
            entries.push(rv_Entry(name, directory));
        }
        Ok(RvList::from_vec(entries))
    }
}

include!(concat!(env!("RUSTV_CORE_DIR"), "/glob_walk.rs"));

#[cfg(windows)]
pub(crate) fn command_matches(pattern: String) -> rustv::RvList<PathBuf> {
    let (root, skip, supported) = host::root(&pattern);
    rustv::rv_command_matches(host::scalars(&pattern), true, root, skip, supported)
}

#[derive(Clone)]
pub struct Paths(Arc<Mutex<Option<rustv::rv_Walk>>>);

pub fn rv_open(pattern: String) -> TaskFuture<Result<Paths, String>> {
    Box::pin(worker(move || {
        let (root, skip, supported) = host::root(&pattern);
        let walk = rustv::rv_prepare(
            host::scalars(&pattern),
            cfg!(windows),
            root,
            skip,
            supported,
        )?;
        Ok(Paths(Arc::new(Mutex::new(Some(walk)))))
    }))
}

pub fn rv_next(paths: Paths) -> TaskFuture<Result<Option<PathBuf>, String>> {
    Box::pin(worker(move || {
        let mut cursor = paths.0.lock().map_err(|_| "glob iterator unavailable")?;
        // Move the work stack through RustV without copying queued paths.
        let (next, outcome) = rustv::rv_advance(cursor.take().ok_or("glob iterator unavailable")?);
        *cursor = Some(next);
        outcome
    }))
}

#[allow(unused, non_snake_case)]
mod collect {
    use super::{rv_next, rv_open};
    use rustv_std::*;
    include!(env!("RUSTV_GLOB_RS"));
}
pub use collect::{rv_matches_segments, rv_paths};
