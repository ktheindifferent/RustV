// SPDX-License-Identifier: GPL-3.0-only
//! Native input for the process and system views. File descriptors keep
//! later reads relative to the selected directory throughout a sample.
use super::scope::{self, Directory, FILE_LIMIT};
use super::{Group, Pressure};
use rustix::fs::{fstatfs, openat, FsWord, Mode, OFlags, PROC_SUPER_MAGIC};
use std::fs::File;
use std::io::Read;

// CGROUP2_SUPER_MAGIC from Linux UAPI include/uapi/linux/magic.h.
const CGROUP2_SUPER_MAGIC: FsWord = 0x6367_7270;

struct Source {
    dir: File,
    kind: FsWord,
}

fn filesystem(file: &File) -> Option<FsWord> {
    Some(fstatfs(file).ok()?.f_type)
}

fn child(parent: &File, part: &str, mode: OFlags) -> Option<File> {
    if matches!(part, "" | "." | "..") || part.contains('/') {
        return None;
    }
    let flags = mode | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    Some(openat(parent, part, flags, Mode::empty()).ok()?.into())
}

impl Source {
    fn at(path: &str, kind: FsWord) -> Option<Self> {
        let mut dir = File::open("/").ok()?;
        if path != "/" {
            for part in path.strip_prefix('/')?.split('/') {
                dir = child(&dir, part, OFlags::PATH | OFlags::DIRECTORY)?;
            }
        }
        (filesystem(&dir)? == kind).then_some(Self { dir, kind })
    }
}

impl Directory for Source {
    fn text(&self, name: &str, limit: usize) -> Option<String> {
        let file = child(&self.dir, name, OFlags::RDONLY | OFlags::NONBLOCK)?;
        if filesystem(&file)? != self.kind || !file.metadata().ok()?.is_file() {
            return None;
        }
        let mut text = String::new();
        file.take(limit as u64 + 1).read_to_string(&mut text).ok()?;
        (text.len() <= limit).then_some(text)
    }
}

pub(super) fn current_group() -> Option<Group> {
    let pid = std::process::id();
    let process = Source::at(&format!("/proc/{pid}"), PROC_SUPER_MAGIC)?;
    scope::read_group(&process, pid, |path| Source::at(path, CGROUP2_SUPER_MAGIC))
}

pub(super) fn system(cpu: bool, memory: bool, io: bool) -> Pressure {
    if !(cpu || memory || io) {
        return Pressure::default();
    }
    let Some(dir) = Source::at("/proc/pressure", PROC_SUPER_MAGIC) else {
        return Pressure::default();
    };
    let read = |requested: bool, name| {
        if requested {
            dir.text(name, FILE_LIMIT)
        } else {
            None
        }
    };
    Pressure {
        p_cpu: read(cpu, "cpu"),
        p_memory: read(memory, "memory"),
        p_io: read(io, "io"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn directory_lookups_reject_links_and_multiple_components() {
        let Ok(dir) = File::open("/proc") else { return };
        let mode = OFlags::PATH | OFlags::DIRECTORY;
        for name in ["", ".", "..", "self", "self/", "1/..", "1\0more"] {
            assert!(child(&dir, name, mode).is_none(), "{name:?}");
        }
        if let Some(real) = child(&dir, &std::process::id().to_string(), mode) {
            assert_eq!(filesystem(&real), Some(PROC_SUPER_MAGIC));
        }
    }

    #[test]
    fn procfs_reads_respect_bounds_and_absent_names() {
        let Some(dir) = Source::at("/proc", PROC_SUPER_MAGIC) else {
            return;
        };
        assert_eq!(dir.text("uptime", 0), None);
        assert_eq!(dir.text("self/status", FILE_LIMIT), None);
        assert_eq!(dir.text(".", FILE_LIMIT), None);
        assert!(Source::at("/proc", CGROUP2_SUPER_MAGIC).is_none());
        let _ = current_group();
    }
}
