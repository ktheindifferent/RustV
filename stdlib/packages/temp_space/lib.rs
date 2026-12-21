// SPDX-License-Identifier: GPL-3.0-only
//! Collision-resistant temporary paths with cleanup tied to the last live handle.

use rustv_std::prelude::TaskFuture;
use std::{path::PathBuf, sync::Arc};

#[derive(Clone)]
pub struct Directory(Arc<tempfile::TempDir>);

#[derive(Clone)]
pub struct File(Arc<tempfile::NamedTempFile>);

fn create_directory() -> Result<Directory, String> {
    let mut builder = tempfile::Builder::new();
    builder.prefix("rustv-");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        builder.permissions(std::fs::Permissions::from_mode(0o700));
    }
    builder
        .tempdir()
        .map(|directory| Directory(Arc::new(directory)))
        .map_err(|error| error.to_string())
}

fn create_file() -> Result<File, String> {
    tempfile::NamedTempFile::new()
        .map(|file| File(Arc::new(file)))
        .map_err(|error| error.to_string())
}

/// Create a unique directory on the SDK worker pool. Keep its handle alive while using its path.
pub fn directory() -> TaskFuture<Result<Directory, String>> {
    Box::pin(rustv_std::worker(create_directory))
}

/// Copy the path without transferring cleanup ownership from the directory handle.
pub fn directory_path(directory: Directory) -> PathBuf {
    directory.0.path().to_path_buf()
}

/// Create a unique empty file on the SDK worker pool. Keep its handle alive while using its path.
pub fn file() -> TaskFuture<Result<File, String>> {
    Box::pin(rustv_std::worker(create_file))
}

/// Copy the path without transferring cleanup ownership from the file handle.
pub fn file_path(file: File) -> PathBuf {
    file.0.path().to_path_buf()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn directory_is_removed_after_its_last_handle_drops() {
        let directory = create_directory().unwrap();
        let path = directory.0.path().to_path_buf();
        let copy = directory.clone();
        drop(directory);
        assert!(path.is_dir());
        drop(copy);
        assert!(!path.exists());
    }

    #[cfg(unix)]
    #[test]
    fn directory_is_private() {
        use std::os::unix::fs::PermissionsExt;

        let directory = create_directory().unwrap();
        let mode = directory.0.path().metadata().unwrap().permissions().mode();
        assert_eq!(mode & 0o077, 0);
    }

    #[test]
    fn file_is_removed_after_its_last_handle_drops() {
        let file = create_file().unwrap();
        let path = file.0.path().to_path_buf();
        let copy = file.clone();
        drop(file);
        assert!(path.is_file());
        drop(copy);
        assert!(!path.exists());
    }

    #[test]
    fn independently_created_paths_are_distinct() {
        let first_directory = create_directory().unwrap();
        let second_directory = create_directory().unwrap();
        let first_file = create_file().unwrap();
        let second_file = create_file().unwrap();
        assert_ne!(first_directory.0.path(), second_directory.0.path());
        assert_ne!(first_file.0.path(), second_file.0.path());
    }
}
