// SPDX-License-Identifier: GPL-3.0-only
//! Native path operations and filesystem handles used by core/fs/fs_paths.rv.
//! Run a full traversal on one worker, including any metadata queries.

use rustv_std::{prelude::TaskFuture, worker, RvList};
use std::path::PathBuf;

use super::fs::Directory;

mod host {
    use super::rustv::rv__Status;
    use std::{io::ErrorKind, path::PathBuf};

    pub(super) fn rv_unix_modes() -> bool {
        cfg!(unix)
    }

    pub(super) fn rv_inspect(name: PathBuf) -> Result<Option<rv__Status>, String> {
        let meta = match std::fs::symlink_metadata(name) {
            Ok(meta) => meta,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.to_string()),
        };
        #[cfg(unix)]
        let mode = {
            use std::os::unix::fs::PermissionsExt;
            u64::from(meta.permissions().mode())
        };
        #[cfg(not(unix))]
        let mode = 0;
        Ok(Some(rv__Status(
            meta.is_symlink(),
            meta.is_dir(),
            meta.is_file(),
            mode,
        )))
    }

    pub(super) fn rv_executable() -> Result<PathBuf, String> {
        std::env::current_exe().map_err(|e| e.to_string())
    }

    pub(super) fn rv_parent(name: PathBuf) -> Option<PathBuf> {
        name.parent().map(PathBuf::from)
    }

    pub(super) fn rv_leaf(name: PathBuf) -> Option<PathBuf> {
        name.file_name().map(PathBuf::from)
    }

    pub(super) fn rv_affix(
        original: PathBuf,
        prefix: String,
        name: PathBuf,
        suffix: String,
    ) -> PathBuf {
        let mut label = std::ffi::OsString::from(prefix);
        label.push(name.as_os_str());
        label.push(suffix);
        original.with_file_name(label)
    }

    pub(super) fn rv_normal(name: String) -> bool {
        std::path::Path::new(&name)
            .components()
            .all(|c| matches!(c, std::path::Component::Normal(_)))
    }

    pub(super) fn rv_joined(mut base: PathBuf, child: PathBuf) -> PathBuf {
        base.push(child);
        base
    }

    pub(super) fn rv_shown(name: PathBuf) -> String {
        name.display().to_string()
    }

    pub(super) fn rv_canonical(name: PathBuf) -> Result<PathBuf, String> {
        name.canonicalize().map_err(|e| e.to_string())
    }

    pub(super) fn rv_subdirs(
        folder: PathBuf,
        full: bool,
        mut visit: impl FnMut(PathBuf) -> Result<(), String>,
    ) -> Result<(), String> {
        for entry in std::fs::read_dir(folder).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            if entry.file_type().map_err(|e| e.to_string())?.is_dir() {
                visit(if full {
                    entry.path()
                } else {
                    entry.file_name().into()
                })?;
            }
        }
        Ok(())
    }
}

include!(concat!(env!("RUSTV_CORE_DIR"), "/fs_paths.rs"));

pub async fn rv_application_dir() -> Result<PathBuf, String> {
    rustv::rv_application_dir()
}

pub async fn rv_sibling(path: PathBuf, prefix: String, suffix: String) -> Result<PathBuf, String> {
    rustv::rv_sibling(path, prefix, suffix)
}

pub fn rv_permissions(path: PathBuf) -> TaskFuture<Result<Option<u64>, String>> {
    Box::pin(worker(move || rustv::rv_permissions(path)))
}

pub fn rv_link_kind(path: PathBuf) -> TaskFuture<Result<String, String>> {
    Box::pin(worker(move || rustv::rv_link_kind(path)))
}

pub fn rv_checked_join(base: PathBuf, relative: String) -> TaskFuture<Result<PathBuf, String>> {
    Box::pin(worker(move || rustv::rv_checked_join(base, relative)))
}

pub fn rv_child_directories(path: PathBuf) -> TaskFuture<Result<RvList<PathBuf>, String>> {
    Box::pin(worker(move || {
        rustv::rv_child_directories(path)
            .map(|children| RvList::from_shared(children.into_shared()))
    }))
}

pub fn rv_directory(path: PathBuf) -> TaskFuture<Result<Directory, String>> {
    Box::pin(worker(move || {
        let (p_location, p_parent, children) = rustv::rv_directory(path)?;
        Ok(Directory {
            p_location,
            p_parent,
            p_children: RvList::from_shared(children.into_shared()),
        })
    }))
}
