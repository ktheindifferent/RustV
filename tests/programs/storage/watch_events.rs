// SPDX-License-Identifier: GPL-3.0-only
//! Exercise every part of the watcher that can run on the build host.
#[path = "watch_linux.rs"]
mod linux;
#[path = "../../../stdlib/modules/fs/watch_events.rs"]
mod queue;

// Hosts with a native stream can also run the portable snapshot worker.
#[cfg(any(
    windows,
    target_os = "linux",
    target_os = "android",
    target_os = "macos"
))]
use queue::{Change, Events};
#[cfg(any(
    windows,
    target_os = "linux",
    target_os = "android",
    target_os = "macos"
))]
use rustv_modules::fs;
#[cfg(any(
    windows,
    target_os = "linux",
    target_os = "android",
    target_os = "macos"
))]
mod native_core {
    include!(concat!(env!("RUSTV_CORE_DIR"), "/native_core.rs"));
}
#[cfg(any(
    windows,
    target_os = "linux",
    target_os = "android",
    target_os = "macos"
))]
#[path = "../../../stdlib/modules/fs/watch_poll.rs"]
mod snapshot;
