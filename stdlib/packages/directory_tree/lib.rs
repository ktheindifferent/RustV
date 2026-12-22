// SPDX-License-Identifier: GPL-3.0-only
//! Traverse directory trees in bounded batches without following symbolic links.

use rustv_std::{prelude::TaskFuture, RvList};
use std::{
    fs,
    path::PathBuf,
    sync::{Arc, Mutex},
};
use walkdir::IntoIter;

#[derive(Clone)]
pub struct Reader(Arc<Mutex<Option<IntoIter>>>);

#[derive(Clone)]
pub struct Entry {
    pub p_path: PathBuf,
    pub p_depth: u64,
    pub p_kind: String,
}

#[derive(Clone)]
pub struct Batch {
    pub p_entries: RvList<Entry>,
    pub p_skipped: u64,
    pub p_finished: bool,
}

fn open_reader(root: PathBuf) -> Result<Reader, String> {
    #[cfg(unix)]
    let root = {
        use std::{
            ffi::OsString,
            os::unix::ffi::{OsStrExt, OsStringExt},
        };
        let bytes = root.as_os_str().as_bytes();
        let end = bytes
            .iter()
            .rposition(|&byte| byte != b'/')
            .map_or(bytes.len(), |i| i + 1);
        PathBuf::from(OsString::from_vec(bytes[..end].to_vec()))
    };
    let metadata = fs::symlink_metadata(&root).map_err(|error| error.to_string())?;
    if !metadata.is_dir() || metadata.file_type().is_symlink() {
        return Err("expected a directory that is not a symbolic link".into());
    }
    let entries = walkdir::WalkDir::new(root)
        .follow_links(false)
        .follow_root_links(false)
        .into_iter();
    Ok(Reader(Arc::new(Mutex::new(Some(entries)))))
}

/// Start a recursive cursor. The root must be a directory, not a final symbolic link.
pub fn open(root: PathBuf) -> TaskFuture<Result<Reader, String>> {
    Box::pin(rustv_std::worker(move || open_reader(root)))
}

/// Return up to 4096 entries in native traversal order. Symbolic links are reported, not followed.
pub fn next(reader: Reader, limit: u64) -> TaskFuture<Result<Batch, String>> {
    Box::pin(rustv_std::worker(move || read_batch(reader, limit)))
}

fn read_batch(reader: Reader, limit: u64) -> Result<Batch, String> {
    if !(1..=4096).contains(&limit) {
        return Err("directory tree batch limit must be between 1 and 4096".into());
    }
    let mut cursor = reader
        .0
        .lock()
        .map_err(|_| "directory tree reader unavailable")?;
    let mut entries = Vec::new();
    let mut skipped = 0;
    for _ in 0..limit {
        let Some(item) = cursor.as_mut().and_then(Iterator::next) else {
            *cursor = None;
            break;
        };
        match item {
            Ok(entry) => {
                let kind = entry.file_type();
                let depth = entry.depth() as u64;
                let p_kind = if kind.is_symlink() {
                    "symlink"
                } else if kind.is_dir() {
                    "directory"
                } else if kind.is_file() {
                    "file"
                } else {
                    "other"
                };
                entries.push(Entry {
                    p_path: entry.into_path(),
                    p_depth: depth,
                    p_kind: p_kind.into(),
                });
            }
            Err(_) => skipped += 1,
        }
    }
    Ok(Batch {
        p_entries: RvList::new(entries),
        p_skipped: skipped,
        p_finished: cursor.is_none(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{collections::HashMap, fs};

    #[test]
    fn walks_nested_entries_in_bounded_batches() {
        let root = tempfile::tempdir().unwrap();
        let nested = root.path().join("nested");
        fs::create_dir(&nested).unwrap();
        fs::write(nested.join("leaf.txt"), b"leaf").unwrap();
        let reader = open_reader(root.path().to_path_buf()).unwrap();
        let first = read_batch(reader.clone(), 2).unwrap();
        assert_eq!(first.p_entries.len(), 2);
        assert!(!first.p_finished);
        let second = read_batch(reader.clone(), 2).unwrap();
        assert_eq!(second.p_entries.len(), 1);
        assert!(second.p_finished);
        let mut observed = HashMap::new();
        for entry in first
            .p_entries
            .as_slice()
            .iter()
            .chain(second.p_entries.as_slice())
        {
            let relative = entry
                .p_path
                .strip_prefix(root.path())
                .unwrap()
                .to_path_buf();
            observed.insert(relative, (entry.p_depth, entry.p_kind.as_str()));
        }
        assert_eq!(observed.get(&PathBuf::new()), Some(&(0, "directory")));
        assert_eq!(
            observed.get(PathBuf::from("nested").as_path()),
            Some(&(1, "directory"))
        );
        assert_eq!(
            observed.get(PathBuf::from("nested/leaf.txt").as_path()),
            Some(&(2, "file"))
        );
    }

    #[test]
    fn rejects_invalid_roots_and_batch_limits() {
        let root = tempfile::tempdir().unwrap();
        assert!(open_reader(root.path().join("missing")).is_err());
        let file = root.path().join("file");
        fs::write(&file, b"x").unwrap();
        assert!(open_reader(file).is_err());
        let reader = open_reader(root.path().to_path_buf()).unwrap();
        assert!(read_batch(reader.clone(), 0).is_err());
        assert!(read_batch(reader, 4097).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn reports_nested_links_without_following_them() {
        use std::os::unix::fs::symlink;
        let root = tempfile::tempdir().unwrap();
        let nested = root.path().join("nested");
        fs::create_dir(&nested).unwrap();
        fs::write(nested.join("leaf.txt"), b"leaf").unwrap();
        symlink(&nested, root.path().join("linked")).unwrap();
        let link_parent = tempfile::tempdir().unwrap();
        let root_link = link_parent.path().join("root-link");
        symlink(root.path(), &root_link).unwrap();
        assert!(open_reader(root_link.clone()).is_err());
        use std::os::unix::ffi::{OsStrExt, OsStringExt};
        let mut link_bytes = root_link.as_os_str().as_bytes().to_vec();
        link_bytes.extend_from_slice(b"///");
        assert!(open_reader(PathBuf::from(std::ffi::OsString::from_vec(link_bytes))).is_err());
        let mut directory_bytes = nested.as_os_str().as_bytes().to_vec();
        directory_bytes.push(b'/');
        assert!(open_reader(PathBuf::from(std::ffi::OsString::from_vec(directory_bytes))).is_ok());
        assert!(open_reader(PathBuf::from("/")).is_ok());
        let reader = open_reader(root.path().to_path_buf()).unwrap();
        let batch = read_batch(reader, 16).unwrap();
        let mut kinds = HashMap::new();
        for entry in batch.p_entries.as_slice() {
            kinds.insert(
                entry
                    .p_path
                    .strip_prefix(root.path())
                    .unwrap()
                    .to_path_buf(),
                entry.p_kind.as_str(),
            );
        }
        assert_eq!(
            kinds.get(PathBuf::from("linked").as_path()),
            Some(&"symlink")
        );
        assert!(!kinds.contains_key(PathBuf::from("linked/leaf.txt").as_path()));
    }
}
