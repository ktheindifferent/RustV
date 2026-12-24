// SPDX-License-Identifier: GPL-3.0-only
//! Wake the RustV directory comparison on BSD vnode notifications.
use super::*;
use rustix::{
    event::kqueue::{self, Event, EventFilter, EventFlags, VnodeEvents},
    fs::{open, FileType, Mode, OFlags},
};
use std::{
    os::fd::{AsRawFd, OwnedFd},
    ptr,
    time::Instant,
};

// Drop the kqueue before any file descriptors registered with it.
struct Monitor {
    queue: OwnedFd,
    files: BTreeMap<i32, (OwnedFd, PathBuf)>,
}

impl Monitor {
    fn open_all(seen: &Snapshot) -> Option<Self> {
        // Large trees and unreadable files can still be monitored by
        // metadata without using all of the process's file descriptors.
        let paths = seen.as_map();
        if paths.is_empty() || paths.len() > 512 {
            return None;
        }
        let mut monitor = Self {
            queue: kqueue::kqueue().ok()?,
            files: BTreeMap::new(),
        };
        let mut changes = Vec::with_capacity(paths.len());
        let mask = VnodeEvents::DELETE
            | VnodeEvents::WRITE
            | VnodeEvents::EXTEND
            | VnodeEvents::ATTRIBUTES
            | VnodeEvents::RENAME
            | VnodeEvents::REVOKE
            | VnodeEvents::LINK;
        for (path, info) in paths {
            // Do not open FIFOs or device files just to observe metadata.
            if !matches!(
                FileType::from_raw_mode(info.p_mode as _),
                FileType::RegularFile | FileType::Directory
            ) {
                return None;
            }
            let file = open(
                path,
                OFlags::RDONLY
                    | OFlags::NOCTTY
                    | OFlags::NONBLOCK
                    | OFlags::CLOEXEC
                    | OFlags::NOFOLLOW,
                Mode::empty(),
            )
            .ok()?;
            let vnode = file.as_raw_fd();
            monitor.files.insert(vnode, (file, path.clone()));
            changes.push(Event::new(
                EventFilter::Vnode { vnode, flags: mask },
                EventFlags::ADD | EventFlags::CLEAR,
                ptr::null_mut(),
            ));
        }
        // SAFETY: each registered descriptor belongs to monitor.files. The
        // queue is closed first on failure, reconfiguration and shutdown.
        let mut empty: [Event; 0] = [];
        unsafe {
            kqueue::kevent(
                &monitor.queue,
                &changes,
                &mut empty[..],
                Some(Duration::ZERO),
            )
        }
        .ok()?;
        Some(monitor)
    }

    fn wait(&self, stop: &AtomicBool) -> rustix::io::Result<Option<PathBuf>> {
        let start = Instant::now();
        let mut ready = [Event::new(
            EventFilter::Read(0),
            EventFlags::empty(),
            ptr::null_mut(),
        )];
        while !stop.load(Ordering::Acquire) && start.elapsed() < Duration::from_secs(2) {
            // SAFETY: no new registrations. All existing descriptors
            // remain owned by this monitor until the queue closes.
            let count = unsafe {
                kqueue::kevent(
                    &self.queue,
                    &[],
                    &mut ready[..],
                    Some(Duration::from_millis(100)),
                )
            }?;
            if count > 0 {
                if let EventFilter::Vnode { vnode, .. } = ready[0].filter() {
                    return Ok(self.files.get(&vnode).map(|(_, p)| p.clone()));
                }
                break;
            }
        }
        Ok(None)
    }
}

pub(super) struct Wake(Option<Monitor>);
impl Wake {
    pub(super) fn arm(seen: &Snapshot) -> Self {
        Self(Monitor::open_all(seen))
    }
    pub(super) fn wait(&mut self, stop: &AtomicBool) -> Option<PathBuf> {
        if let Some(monitor) = &self.0 {
            if let Ok(hint) = monitor.wait(stop) {
                return hint;
            }
            self.0 = None;
        }
        thread::park_timeout(Duration::from_millis(200));
        None
    }
}
