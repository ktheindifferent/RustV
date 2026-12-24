// SPDX-License-Identifier: GPL-3.0-only
//! Bounded copies. A destination name only appears after the whole copy succeeds.
use super::{
    file_stamp::metadata_stamp,
    fs::regular_reader,
    fs_directory::{destination, link, Workspace},
    fs_write::rustv,
    output_file,
    scoped_fs::confined_file,
    tree_walk,
};
use rustv_std::{prelude::TaskFuture, worker};
use std::{
    cell::Cell,
    fs::{self, File},
    io::{self, Read},
    path::{Path, PathBuf},
};

#[derive(Clone)]
pub struct CopyReport {
    pub p_files: u64,
    pub p_directories: u64,
    pub p_bytes: u64,
}

fn copy_contents(source: &Path, input: File, mut output: &File, limit: u64) -> io::Result<u64> {
    let metadata = input.metadata()?;
    let stamp = metadata_stamp(&metadata).map_err(io::Error::other)?;
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;
    #[cfg(unix)]
    let mode = u64::from(metadata.permissions().mode());
    #[cfg(not(unix))]
    let mode = 0;
    let handle = output;
    rustv::rv__copy_bytes(
        source.to_owned(), metadata.is_file() && !link(&metadata), stamp.p_size, limit, mode,
        |budget| io::copy(&mut (&input).take(budget), &mut output).map_err(|e| e.to_string()),
        || {
            let current = fs::symlink_metadata(source).map_err(|e| e.to_string())?;
            Ok(current.is_file() && !link(&current)
                && metadata_stamp(&input.metadata().map_err(|e| e.to_string())?)? == stamp
                && metadata_stamp(&current)? == stamp)
        },
        |_mode| {
            #[cfg(unix)]
            handle.set_permissions(fs::Permissions::from_mode(_mode as u32))
                .map_err(|e| e.to_string())?;
            handle.sync_all().map_err(|e| e.to_string())
        },
    ).map_err(io::Error::other)
}

pub fn rv_copy_file(
    source: PathBuf,
    target: PathBuf,
    maximum_bytes: u64,
) -> TaskFuture<Result<u64, String>> {
    Box::pin(worker(move || {
        let target = destination(target).map_err(|e| e.to_string())?;
        let metadata = fs::symlink_metadata(&source).map_err(|e| e.to_string())?;
        let parent = target.parent().ok_or("missing parent")?;
        let pending = Cell::new(None);
        rustv::rv_copy_file(
            link(&metadata), maximum_bytes,
            |mode, limit| {
                let input = regular_reader(&source)?;
                let file = output_file::temporary(parent, mode).map_err(|e| e.to_string())?;
                let size = copy_contents(&source, input, file.as_file(), limit).map_err(|e| e.to_string())?;
                pending.set(Some(file));
                Ok(size)
            },
            || pending.take().expect("staged file")
                .persist_noclobber(&target).map_err(|e| e.to_string()),
        )
    }))
}

fn make_folder(source: &Path, stage: &Workspace, path: &Path, _mode: u64) -> io::Result<()> {
    let name = path.strip_prefix(source).map_err(io::Error::other)?;
    let meta = fs::symlink_metadata(path)?;
    if link(&meta) || !meta.is_dir() {
        return Err(io::Error::other(format!(
            "{} changed while copying",
            path.display()
        )));
    }
    // A case-insensitive alias or a bind mount can defeat a path-prefix test.
    if stage.is_same_directory(path)? {
        return Err(io::Error::other("cannot copy a directory inside itself"));
    }
    let dir = &mut fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        dir.mode(_mode as u32);
    }
    dir.create(stage.path().join(name))
}

fn transfer(source: &Path, stage: &Workspace, path: &Path, remaining: u64, _mode: u64) -> io::Result<u64> {
    let name = path.strip_prefix(source).map_err(io::Error::other)?;
    let meta = fs::symlink_metadata(path)?;
    if link(&meta) || !meta.is_file() {
        return Err(io::Error::other(format!(
            "{} changed while copying",
            path.display()
        )));
    }
    let input = confined_file(source, name)?;
    let mut options = File::options();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(_mode as u32);
    }
    let file = options.open(stage.path().join(name))?;
    copy_contents(path, input, &file, remaining)
}

fn copy_tree(
    source: PathBuf,
    target: PathBuf,
    maximum_entries: u64,
    maximum_bytes: u64,
) -> io::Result<CopyReport> {
    let target = destination(target)?;
    let source = tree_walk::root_name(source);
    let root = fs::symlink_metadata(&source)?;
    let pending = Cell::new(None);
    let (p_files, p_directories, p_bytes) = rustv::rv_copy_tree(
        root.is_dir(), link(&root), maximum_entries, maximum_bytes,
        || {
            let source = source.canonicalize().map_err(|e| e.to_string())?;
            let parent = target.parent().ok_or("missing parent")?
                .canonicalize().map_err(|e| e.to_string())?;
            let nested = parent.starts_with(&source);
            Ok((source, parent, nested))
        },
        |source, parent, entries, bytes, dir_mode, file_mode| {
            let stage = Workspace::new(&parent).map_err(|e| e.to_string())?;
            let counts = tree_walk::rustv::rv_copy_tree(
                source.clone(), entries, bytes,
                |path| make_folder(&source, &stage, &path, dir_mode).map_err(|e| e.to_string()),
                |path, remaining| transfer(&source, &stage, &path, remaining, file_mode)
                    .map_err(|e| e.to_string()),
            )?;
            pending.set(Some(stage));
            Ok(counts)
        },
        || pending.take().expect("staged tree").publish(&target).map_err(|e| e.to_string()),
    ).map_err(io::Error::other)?;
    Ok(CopyReport {
        p_files,
        p_directories,
        p_bytes,
    })
}

pub fn rv_copy_tree(
    source: PathBuf,
    target: PathBuf,
    maximum_entries: u64,
    maximum_bytes: u64,
) -> TaskFuture<Result<CopyReport, String>> {
    Box::pin(worker(move || {
        copy_tree(source, target, maximum_entries, maximum_bytes).map_err(|e| e.to_string())
    }))
}
