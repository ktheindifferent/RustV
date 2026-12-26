// SPDX-License-Identifier: GPL-3.0-only
//! Resolve the calling process's unified hierarchy in its own mount view.
//! Keep mount selection independent of native calls for fixture tests.
use super::{Group, Pressure};

#[cfg(test)]
pub(super) const FILE_LIMIT: usize = 16 * 1024;

include!(concat!(env!("RUSTV_CORE_DIR"), "/pressure_scope.rs"));

#[cfg(target_os = "linux")]
#[path = "../../metric_text.rs"]
pub(super) mod metric_text;

pub(super) trait Directory {
    fn text(&self, file: &str, limit: usize) -> Option<String>;
}

impl From<rustv::rv__PressureData> for Pressure {
    fn from(data: rustv::rv__PressureData) -> Self {
        Self {
            p_cpu: data.p_cpu,
            p_memory: data.p_memory,
            p_io: data.p_io,
        }
    }
}

pub(super) fn read_system<D: Directory>(
    cpu: bool,
    memory: bool,
    io: bool,
    open: impl Fn() -> Option<D>,
) -> Pressure {
    // Open at most once and skip the native lookup when no group was requested.
    let mut source = None;
    rustv::rv__pressure_system(cpu, memory, io, |name, limit| {
        let dir = source.get_or_insert_with(&open);
        dir.as_ref()?.text(&name, limit as usize)
    })
    .into()
}

pub(super) fn read_group<D: Directory>(
    process: &impl Directory,
    pid: u32,
    open: impl Fn(&str) -> Option<D>,
) -> Option<Group> {
    // Both callbacks share the same open directory throughout a sample.
    let selected = std::cell::RefCell::new(None);
    let group = rustv::rv__pressure_group(
        pid.into(),
        |file, limit| process.text(&file, limit as usize),
        |path| {
            let dir = open(&path);
            let found = dir.is_some();
            selected.replace(dir);
            found
        },
        |file, limit| selected.borrow().as_ref()?.text(&file, limit as usize),
    )?;
    Some(Group {
        p_non_root: group.p_non_root,
        p_pressure: group.p_pressure.into(),
        p_memory_current: group.p_memory_current,
        p_memory_max: group.p_memory_max,
        p_cpu_max: group.p_cpu_max,
        p_cpu_stat: group.p_cpu_stat,
    })
}

#[cfg(test)]
mod tests;
