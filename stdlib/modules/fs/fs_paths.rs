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

    pub(super) fn rv_resolve(name: PathBuf) -> Result<PathBuf, super::rustv::rv__PathIssue> {
        name.canonicalize().map_err(super::issue)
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

fn issue(error: std::io::Error) -> rustv::rv__PathIssue {
    use std::io::ErrorKind;
    rustv::rv__PathIssue(
        error.to_string(),
        error.kind() == ErrorKind::Interrupted,
        error.kind() == ErrorKind::NotFound,
        error.kind() == ErrorKind::AlreadyExists,
    )
}

pub fn rv_exists(path: PathBuf) -> TaskFuture<Result<bool, String>> {
    Box::pin(worker(move || {
        rustv::rv_exists(|| {
            // A Windows sharing violation or an inaccessible reparse
            // point can still establish that the name exists.
            #[cfg(windows)]
            let present = path.try_exists();
            #[cfg(not(windows))]
            let present = std::fs::metadata(&path).map(|_| true);
            present.map_err(issue)
        })
    }))
}

pub fn rv_is_directory(path: PathBuf) -> TaskFuture<Result<bool, String>> {
    Box::pin(worker(move || {
        rustv::rv_is_directory(|| std::fs::metadata(&path).map(|m| m.is_dir()).map_err(issue))
    }))
}

pub fn rv_canonical(path: PathBuf) -> TaskFuture<Result<PathBuf, String>> {
    Box::pin(worker(move || {
        rustv::rv_canonical(|| path.canonicalize().map_err(issue))
    }))
}

pub fn rv_remove_file(path: PathBuf) -> TaskFuture<Result<(), String>> {
    Box::pin(worker(move || {
        rustv::rv_remove_file(|| std::fs::remove_file(&path).map_err(issue))
    }))
}

pub fn rv_create_dirs(path: PathBuf) -> TaskFuture<Result<(), String>> {
    Box::pin(worker(move || {
        let name = super::fs_lexical::Native::new(&path);
        let prefix = |end| name.part((0, end)).expect("native directory prefix");
        rustv::rv_create_dirs(
            name.len(),
            |end| name.parent_at(end),
            |end| std::fs::create_dir(prefix(end)).map_err(issue),
            |end| prefix(end).is_dir(),
        )
    }))
}
