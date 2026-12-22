// SPDX-License-Identifier: GPL-3.0-only
//! Bounded copies. A destination name only appears after the whole copy succeeds.
use super::{
    file_stamp::metadata_stamp,
    fs::regular_reader,
    fs_directory::{destination, link, Workspace},
    output_file,
    scoped_fs::confined_file,
    tree_walk,
};
use rustv_std::{prelude::TaskFuture, worker};
use std::{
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

fn copy_contents(source: &Path, input: File, output: &mut File, limit: u64) -> io::Result<u64> {
    let metadata = input.metadata()?;
    if !metadata.is_file() || link(&metadata) {
        return Err(io::Error::other("expected a regular file"));
    }
    let stamp = metadata_stamp(&metadata).map_err(io::Error::other)?;
    if stamp.p_size > limit {
        return Err(io::Error::other("copy exceeds byte limit"));
    }
    let mut bounded = (&input).take(stamp.p_size.saturating_add(1));
    let size = io::copy(&mut bounded, output)?;
    let current = fs::symlink_metadata(source)?;
    if size != stamp.p_size
        || !current.is_file()
        || link(&current)
        || metadata_stamp(&input.metadata()?).map_err(io::Error::other)? != stamp
        || metadata_stamp(&current).map_err(io::Error::other)? != stamp
    {
        return Err(io::Error::other(format!(
            "{} changed while copying",
            source.display()
        )));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = 0o600 | (metadata.permissions().mode() & 0o100);
        output.set_permissions(fs::Permissions::from_mode(mode))?;
    }
    output.sync_all()?;
    Ok(size)
}

pub fn rv_copy_file(
    source: PathBuf,
    target: PathBuf,
    maximum_bytes: u64,
) -> TaskFuture<Result<u64, String>> {
    Box::pin(worker(move || {
        let target = destination(target).map_err(|e| e.to_string())?;
        if link(&fs::symlink_metadata(&source).map_err(|e| e.to_string())?) {
            return Err("cannot copy a link".into());
        }
        let input = regular_reader(&source)?;
        let mut file = output_file::temporary(target.parent().ok_or("missing parent")?, 0o600)
            .map_err(|e| e.to_string())?;
        let size = copy_contents(&source, input, file.as_file_mut(), maximum_bytes)
            .map_err(|e| e.to_string())?;
        file.persist_noclobber(target).map_err(|e| e.to_string())?;
        Ok(size)
    }))
}

fn make_folder(source: &Path, stage: &Workspace, path: &Path) -> io::Result<()> {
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
        dir.mode(0o700);
    }
    dir.create(stage.path().join(name))
}

fn transfer(source: &Path, stage: &Workspace, path: &Path, remaining: u64) -> io::Result<u64> {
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
        options.mode(0o600);
    }
    let mut file = options.open(stage.path().join(name))?;
    copy_contents(path, input, &mut file, remaining)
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
    if !root.is_dir() || link(&root) {
        return Err(io::Error::other(
            "copy source must be a directory without a link",
        ));
    }
    let source = source.canonicalize()?;
    let parent = target
        .parent()
        .ok_or_else(|| io::Error::other("missing parent"))?
        .canonicalize()?;
    if parent.starts_with(&source) {
        return Err(io::Error::other("cannot copy a directory inside itself"));
    }
    let mut stage = Workspace::new(&parent)?;
    let (p_files, p_directories, p_bytes) = tree_walk::rustv::rv_copy_tree(
        source.clone(),
        maximum_entries,
        maximum_bytes,
        |path| make_folder(&source, &stage, &path).map_err(|e| e.to_string()),
        |path, remaining| transfer(&source, &stage, &path, remaining).map_err(|e| e.to_string()),
    )
    .map_err(io::Error::other)?;
    stage.publish(&target)?;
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
