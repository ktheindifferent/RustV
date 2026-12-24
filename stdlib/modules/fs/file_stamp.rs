// SPDX-License-Identifier: GPL-3.0-only
use rustv_std::{prelude::TaskFuture, worker};
use std::{fs, path::PathBuf};
use super::fs_write::rustv;

#[derive(Clone, PartialEq, Eq)]
pub struct FileStamp {
    pub p_size: u64,
    #[cfg(unix)]
    identity: (u64, u64, i64, i64, i64, i64),
    #[cfg(not(unix))]
    modified: std::time::SystemTime,
}

pub fn rv_file_stamp(path: PathBuf) -> TaskFuture<Result<FileStamp, String>> {
    Box::pin(worker(move || {
        let metadata = fs::symlink_metadata(&path)
            .map_err(|e| format!("cannot inspect {}: {e}", path.display()))?;
        rustv::rv_file_stamp(path, metadata.is_file(), || metadata_stamp(&metadata))
    }))
}

pub(super) fn metadata_stamp(metadata: &fs::Metadata) -> Result<FileStamp, String> {
    #[cfg(unix)]
    use std::os::unix::fs::MetadataExt;
    Ok(FileStamp {
        p_size: metadata.len(),
        #[cfg(unix)]
        identity: (
            metadata.dev(),
            metadata.ino(),
            metadata.mtime(),
            metadata.mtime_nsec(),
            metadata.ctime(),
            metadata.ctime_nsec(),
        ),
        #[cfg(not(unix))]
        modified: metadata.modified().map_err(|e| e.to_string())?,
    })
}

pub fn rv_entry_exists(path: PathBuf) -> TaskFuture<Result<bool, String>> {
    Box::pin(worker(move || super::fs_paths::rustv::rv_entry_exists(path)))
}

#[derive(Clone)]
pub struct DirectoryEntry {
    pub p_path: PathBuf,
    pub p_kind: String,
}

pub fn rv_entries(
    directory: PathBuf,
) -> TaskFuture<Result<rustv_std::RvList<DirectoryEntry>, String>> {
    Box::pin(worker(move || {
        let failed = |e| format!("cannot read {}: {e}", directory.display());
        let mut entries = fs::read_dir(&directory).map_err(failed)?;
        let items = super::fs_paths::rustv::rv_entries(|| {
            let Some(entry) = entries.next().transpose().map_err(failed)? else {
                return Ok(None);
            };
            let path = entry.path();
            let ty = entry
                .file_type()
                .map_err(|e| format!("cannot inspect {}: {e}", path.display()))?;
            Ok(Some((path, ty.is_symlink(), ty.is_dir(), ty.is_file())))
        })?;
        Ok(rustv_std::RvList::new(
            items
                .into_vec()
                .into_iter()
                .map(|(p_path, p_kind)| DirectoryEntry { p_path, p_kind })
                .collect(),
        ))
    }))
}

/// Stamp inspection and removal share a blocking worker. Other writers
/// still need external coordination between these filesystem operations.
pub fn rv_remove_stamped(path: PathBuf, stamp: FileStamp) -> TaskFuture<Result<(), String>> {
    Box::pin(worker(move || {
        let folder = std::cell::Cell::new(None);
        rustv::rv_remove_stamped(
            path.clone(),
            |parent| {
                folder.set(Some(fs::File::open(parent).map_err(|e| e.to_string())?));
                Ok(())
            },
            || {
                let metadata = fs::symlink_metadata(&path)
                    .map_err(|e| format!("cannot inspect {}: {e}", path.display()))?;
                Ok(metadata.is_file() && metadata_stamp(&metadata)? == stamp)
            },
            || fs::remove_file(&path).map_err(|e| e.to_string()),
            || folder.take().expect("open parent").sync_all().map_err(|e| e.to_string()),
        )
    }))
}
