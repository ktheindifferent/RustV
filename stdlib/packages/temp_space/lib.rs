// SPDX-License-Identifier: GPL-3.0-only
//! Collision-resistant temporary paths with cleanup tied to the last live handle.

use rustv_std::prelude::TaskFuture;
use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::Arc,
};

#[derive(Clone)]
pub struct Directory(Arc<DirectoryEntry>);

#[derive(Clone)]
pub struct File(Arc<FileEntry>);

struct DirectoryEntry {
    owned: tempfile::TempDir,
    identity: same_file::Handle,
}

struct FileEntry {
    owned: tempfile::NamedTempFile,
    identity: same_file::Handle,
}

fn entry_identity(path: &Path, directory: bool) -> io::Result<same_file::Handle> {
    let metadata = fs::symlink_metadata(path)?;
    #[cfg(windows)]
    let link = {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
        metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
    };
    #[cfg(not(windows))]
    let link = metadata.is_symlink();
    if link || (directory && !metadata.is_dir()) || (!directory && !metadata.is_file()) {
        return Err(io::Error::other("temporary entry changed"));
    }
    same_file::Handle::from_path(path)
}

impl Drop for DirectoryEntry {
    fn drop(&mut self) {
        if entry_identity(self.owned.path(), true).ok().as_ref() != Some(&self.identity) {
            self.owned.disable_cleanup(true);
        }
    }
}

impl Drop for FileEntry {
    fn drop(&mut self) {
        if entry_identity(self.owned.path(), false).ok().as_ref() != Some(&self.identity) {
            self.owned.disable_cleanup(true);
        }
    }
}

fn create_directory() -> Result<Directory, String> {
    let mut builder = tempfile::Builder::new();
    builder.prefix("rustv-");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        builder.permissions(std::fs::Permissions::from_mode(0o700));
    }
    // On identity-capture failure, leave the unverified path rather than deleting it.
    let mut owned = builder
        .disable_cleanup(true)
        .tempdir()
        .map_err(|error| error.to_string())?;
    let identity = entry_identity(owned.path(), true).map_err(|error| error.to_string())?;
    owned.disable_cleanup(false);
    Ok(Directory(Arc::new(DirectoryEntry { owned, identity })))
}

fn create_file() -> Result<File, String> {
    // On identity-capture failure, leave the unverified path rather than deleting it.
    let mut owned = tempfile::Builder::new()
        .disable_cleanup(true)
        .tempfile()
        .map_err(|error| error.to_string())?;
    let identity = owned
        .as_file()
        .try_clone()
        .and_then(same_file::Handle::from_file)
        .map_err(|error| error.to_string())?;
    owned.disable_cleanup(false);
    Ok(File(Arc::new(FileEntry { owned, identity })))
}

/// Create a unique directory on the SDK worker pool. Keep its handle alive while using its path.
pub fn directory() -> TaskFuture<Result<Directory, String>> {
    Box::pin(rustv_std::worker(create_directory))
}

/// Copy the path without transferring cleanup ownership from the directory handle.
pub fn directory_path(directory: Directory) -> PathBuf {
    directory.0.owned.path().to_path_buf()
}

/// Create a unique empty file on the SDK worker pool. Keep its handle alive while using its path.
pub fn file() -> TaskFuture<Result<File, String>> {
    Box::pin(rustv_std::worker(create_file))
}

/// Copy the path without transferring cleanup ownership from the file handle.
pub fn file_path(file: File) -> PathBuf {
    file.0.owned.path().to_path_buf()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn directory_is_removed_after_its_last_handle_drops() {
        let directory = create_directory().unwrap();
        let path = directory_path(directory.clone());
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
        let mode = directory_path(directory.clone())
            .metadata()
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o077, 0);
    }

    #[test]
    fn file_is_removed_after_its_last_handle_drops() {
        let file = create_file().unwrap();
        let path = file_path(file.clone());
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
        assert_ne!(
            directory_path(first_directory),
            directory_path(second_directory)
        );
        assert_ne!(file_path(first_file), file_path(second_file));
    }

    #[test]
    fn replacement_directory_survives_the_last_handle() {
        let holding = tempfile::tempdir().unwrap();
        let directory = create_directory().unwrap();
        let path = directory_path(directory.clone());
        let moved = holding.path().join("moved");
        fs::rename(&path, &moved).unwrap();
        fs::create_dir(&path).unwrap();
        fs::write(path.join("replacement"), b"keep").unwrap();
        let copy = directory.clone();
        drop(directory);
        assert!(path.is_dir());
        drop(copy);
        assert_eq!(fs::read(path.join("replacement")).unwrap(), b"keep");
        assert!(moved.is_dir());
        fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn replacement_file_survives_the_last_handle() {
        let holding = tempfile::tempdir().unwrap();
        let file = create_file().unwrap();
        let path = file_path(file.clone());
        let moved = holding.path().join("moved");
        fs::rename(&path, &moved).unwrap();
        fs::write(&path, b"keep").unwrap();
        let copy = file.clone();
        drop(file);
        assert!(path.is_file());
        drop(copy);
        assert_eq!(fs::read(&path).unwrap(), b"keep");
        assert!(moved.is_file());
        fs::remove_file(path).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn symlinks_to_original_entries_survive_cleanup() {
        use std::os::unix::fs::symlink;

        let holding = tempfile::tempdir().unwrap();
        let directory = create_directory().unwrap();
        let file = create_file().unwrap();
        let directory_path = directory_path(directory.clone());
        let file_path = file_path(file.clone());
        let moved_directory = holding.path().join("directory");
        let moved_file = holding.path().join("file");
        fs::rename(&directory_path, &moved_directory).unwrap();
        fs::rename(&file_path, &moved_file).unwrap();
        symlink(&moved_directory, &directory_path).unwrap();
        symlink(&moved_file, &file_path).unwrap();
        drop(directory);
        drop(file);
        assert!(fs::symlink_metadata(&directory_path).unwrap().is_symlink());
        assert!(fs::symlink_metadata(&file_path).unwrap().is_symlink());
        assert!(moved_directory.is_dir());
        assert!(moved_file.is_file());
        fs::remove_file(directory_path).unwrap();
        fs::remove_file(file_path).unwrap();
    }
}
