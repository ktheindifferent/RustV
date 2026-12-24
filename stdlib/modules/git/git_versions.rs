// SPDX-License-Identifier: GPL-3.0-only
use super::{TaskFuture, worker};
use std::path::PathBuf;

/// Read an indexed blob or the blob at a committed revision, up to the caller's bound.
pub fn rv_snapshot_text(root: PathBuf, revision: Option<String>, path: String, limit: u64) -> TaskFuture<Option<String>> {
    Box::pin(worker(move || {
        use std::path::{Component, Path};
        let path = Path::new(&path);
        if path.as_os_str().is_empty() || !path.components().all(|c| matches!(c, Component::Normal(_))) {
            return None;
        }
        let repo = super::open_repository(&root).ok()?;
        let id = match revision {
            Some(revision) => repo.revparse_single(&revision).ok()?.peel_to_tree().ok()?.get_path(path).ok()?.id(),
            None => repo.index().ok()?.get_path(path, 0)?.id,
        };
        let (size, _) = repo.odb().ok()?.read_header(id).ok()?;
        if size as u64 > limit { return None; }
        let blob = repo.find_blob(id).ok()?;
        Some(String::from_utf8_lossy(blob.content()).into_owned())
    }))
}
