// SPDX-License-Identifier: GPL-3.0-only
use super::Performance;
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};

include!(concat!(env!("RUSTV_CORE_DIR"), "/windows_counters.rs"));

pub(super) trait Counters {
    type Handle;
    fn add(&mut self, path: &str) -> Option<Self::Handle>;
    fn collect(&mut self) -> bool;
    fn formatted(&self, handle: Self::Handle) -> Option<(u32, f64)>;
}

pub(super) fn read<Q: Counters>(
    query: &mut Q,
    cpu: bool,
    memory: bool,
    disk: bool,
    wait: impl FnMut(),
) -> Option<Performance> {
    let handles: Vec<_> = rustv::rv__counter_paths(cpu, memory, disk)
        .into_vec()
        .into_iter()
        .map(|path| path.and_then(|name| query.add(&name)))
        .collect();
    let active = handles.iter().any(Option::is_some);
    if !rustv::rv__counter_interval(active, || query.collect(), wait) {
        return None;
    }
    let readings = handles
        .into_iter()
        .map(|handle| {
            let (status, value) = query.formatted(handle?)?;
            Some((u64::from(status), value))
        })
        .collect();
    let values = rustv::rv__counter_values(rustv::RvList::new(readings))?;
    let [cpu, queue, available, pages, reads, writes, latency]: [_; 7] =
        values.into_vec().try_into().ok()?;
    Some(Performance {
        p_cpu_percent: cpu,
        p_queue_length: queue,
        p_available_mb: available,
        p_pages_per_second: pages,
        p_reads_per_second: reads,
        p_writes_per_second: writes,
        p_seconds_per_transfer: latency,
    })
}

// Some providers can stall inside a native call. Bound the caller's wait
// and keep the slot occupied until that call really returns.
#[cfg(windows)]
pub(super) fn bounded(
    work: impl FnOnce() -> Option<Performance> + Send + 'static,
) -> Option<Performance> {
    static ACTIVE: AtomicBool = AtomicBool::new(false);
    with_slot(&ACTIVE, Duration::from_secs(3), work)
}

fn with_slot(
    active: &'static AtomicBool,
    limit: Duration,
    work: impl FnOnce() -> Option<Performance> + Send + 'static,
) -> Option<Performance> {
    if active.swap(true, Ordering::AcqRel) {
        return None;
    }
    struct Slot(&'static AtomicBool);
    impl Drop for Slot {
        fn drop(&mut self) {
            self.0.store(false, Ordering::Release);
        }
    }
    let slot = Slot(active);
    let (tx, rx) = mpsc::sync_channel(1);
    thread::Builder::new()
        .spawn(move || {
            let value = work();
            drop(slot);
            let _ = tx.send(value);
        })
        .ok()?;
    rx.recv_timeout(limit).ok()?
}

#[cfg(test)]
mod tests;
