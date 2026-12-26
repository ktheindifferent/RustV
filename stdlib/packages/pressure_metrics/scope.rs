// SPDX-License-Identifier: GPL-3.0-only
//! Resolve the calling process's unified hierarchy in its own mount view.
//! Keep mount selection independent of native calls for fixture tests.
use super::{Group, Pressure};

pub(super) const FILE_LIMIT: usize = 16 * 1024;
const MEMBERSHIP_LIMIT: usize = 64 * 1024;
const MOUNTS_LIMIT: usize = 256 * 1024;

include!(concat!(env!("RUSTV_CORE_DIR"), "/pressure_scope.rs"));

pub(super) trait Directory {
    fn text(&self, file: &str, limit: usize) -> Option<String>;
}

pub(super) fn read_group<D: Directory>(
    process: &impl Directory,
    pid: u32,
    open: impl Fn(&str) -> Option<D>,
) -> Option<Group> {
    let membership = process.text("cgroup", MEMBERSHIP_LIMIT)?;
    let member = rustv::rv__pressure_member(membership.clone())?;
    let table = process.text("mountinfo", MOUNTS_LIMIT)?;
    let non_root = member != "/";
    for path in rustv::rv__pressure_candidates(table, member).into_vec() {
        let Some(dir) = open(&path) else { continue };
        let read = |name| dir.text(name, FILE_LIMIT);
        let present = || {
            read("cgroup.procs").is_some_and(|rows| rustv::rv__pressure_present(rows, pid.into()))
        };
        if !present() {
            continue;
        }
        let group = Group {
            p_non_root: non_root,
            p_pressure: Pressure {
                p_cpu: read("cpu.pressure"),
                p_memory: read("memory.pressure"),
                p_io: read("io.pressure"),
            },
            p_memory_current: read("memory.current"),
            p_memory_max: read("memory.max"),
            p_cpu_max: read("cpu.max"),
            p_cpu_stat: read("cpu.stat"),
        };
        // Re-read both views. In particular, a move must not make us
        // silently substitute a wider mount after a partially read group.
        if process.text("cgroup", MEMBERSHIP_LIMIT)? != membership || !present() {
            return None;
        }
        return Some(group);
    }
    None
}

#[cfg(test)]
mod tests;
