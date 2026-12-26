// SPDX-License-Identifier: GPL-3.0-only
//! Linux descriptor ownership and blocking I/O for core/fs/inotify.rv.
use super::{Change, Events};
use rustix::fs::inotify::{self, CreateFlags};
use std::{
    collections::BTreeMap,
    net::Shutdown,
    os::{fd::OwnedFd, unix::net::UnixStream},
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread,
};

include!(concat!(env!("RUSTV_CORE_DIR"), "/inotify.rs"));

fn open() -> Result<OwnedFd, String> {
    inotify::init(CreateFlags::CLOEXEC | CreateFlags::NONBLOCK).map_err(|e| e.to_string())
}

struct Listener {
    stop: UnixStream,
    source: host::Source,
    handle: thread::JoinHandle<()>,
}

impl Listener {
    fn stop(self) {
        self.source.stopping.store(true, Ordering::Release);
        let _ = self.stop.shutdown(Shutdown::Both);
        let _ = self.handle.join();
    }
}

pub(super) struct State {
    initial: Option<OwnedFd>,
    paths: BTreeMap<PathBuf, bool>,
    reader: Option<Listener>,
    events: Arc<Events>,
}

impl State {
    pub(super) fn new(events: Arc<Events>) -> Result<Self, String> {
        Ok(Self {
            initial: Some(open()?),
            paths: BTreeMap::new(),
            reader: None,
            events,
        })
    }

    pub(super) fn install(&mut self, paths: BTreeMap<PathBuf, bool>) -> Result<bool, String> {
        if paths.is_empty() {
            if let Some(reader) = self.reader.take() {
                reader.stop();
            }
            self.paths.clear();
            return Ok(false);
        }
        if let Some(reader) = &self.reader {
            if self.paths == paths
                && !reader.source.stale.load(Ordering::Acquire)
                && !reader.handle.is_finished()
            {
                return Ok(true);
            }
        }

        // Prepare a complete replacement before switching readers. A missing
        // root or a descriptor limit leaves the previous subscription intact.
        let fd = match self.initial.take() {
            Some(fd) => fd,
            None => open()?,
        };
        let (stop, wake) = UnixStream::pair().map_err(|e| e.to_string())?;
        let source = Arc::new(host::Input {
            fd,
            wake,
            events: self.events.clone(),
            stale: AtomicBool::new(false),
            stopping: AtomicBool::new(false),
        });
        let nodes = rustv::rv_register(source.clone(), paths.clone().into())?;
        let input = source.clone();
        let handle = thread::Builder::new()
            .name("rustv-watch".into())
            .spawn(move || {
                if let Err(reason) = rustv::rv_listen(input.clone(), nodes) {
                    if !input.stopping.load(Ordering::Acquire) {
                        input.stale.store(true, Ordering::Release);
                        input.events.push(Change::rescan(reason));
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        if let Some(old) = self.reader.replace(Listener {
            stop,
            source,
            handle,
        }) {
            old.stop();
        }
        self.paths = paths;
        Ok(true)
    }
}

impl Drop for State {
    fn drop(&mut self) {
        if let Some(reader) = self.reader.take() {
            reader.stop();
        }
    }
}

mod host {
    use super::rustv::{rv_Event, RvList};
    use super::*;
    use rustix::{
        event::{poll, PollFd, PollFlags},
        fs::inotify::WatchFlags as Watch,
        io::Errno,
    };
    use std::{ffi::OsStr, fs, io, mem::MaybeUninit, os::unix::ffi::OsStrExt};

    pub(crate) type Source = Arc<Input>;

    pub(crate) struct Input {
        pub(super) fd: OwnedFd,
        pub(super) wake: UnixStream,
        pub(super) events: Arc<Events>,
        pub(super) stale: AtomicBool,
        pub(super) stopping: AtomicBool,
    }

    pub(super) fn rv_attach(
        source: Source,
        name: PathBuf,
        root: bool,
    ) -> Result<Option<(u64, bool)>, String> {
        if source.stopping.load(Ordering::Acquire) {
            return Err("watch closed".into());
        }
        let mut mask = Watch::ATTRIB
            | Watch::MODIFY
            | Watch::CREATE
            | Watch::DELETE
            | Watch::DELETE_SELF
            | Watch::MOVE_SELF
            | Watch::MOVED_FROM
            | Watch::MOVED_TO;
        if !root {
            mask |= Watch::DONT_FOLLOW | Watch::ONLYDIR;
        }
        match inotify::add_watch(&source.fd, &name, mask) {
            Ok(id) => Ok(Some((id as u64, !root || name.is_dir()))),
            Err(Errno::NOENT | Errno::NOTDIR | Errno::LOOP) if !root => Ok(None),
            Err(e) => Err(format!("{}: {e}", name.display())),
        }
    }

    pub(super) fn rv_detach(source: Source, id: u64) {
        let _ = inotify::remove_watch(&source.fd, id as i32);
    }

    pub(super) fn rv_folders(name: PathBuf) -> Result<RvList<PathBuf>, String> {
        let mut children = Vec::new();
        let stream = match fs::read_dir(&name) {
            Ok(stream) => stream,
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
                ) =>
            {
                return Ok(RvList::new(children));
            }
            Err(e) => return Err(format!("{}: {e}", name.display())),
        };
        for item in stream {
            let item = item.map_err(|e| e.to_string())?;
            match item.file_type() {
                Ok(kind) if kind.is_dir() => children.push(item.path()),
                Ok(_) => {}
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => return Err(format!("{}: {e}", item.path().display())),
            }
        }
        Ok(RvList::new(children))
    }

    pub(super) fn rv_under(name: PathBuf, base: PathBuf) -> bool {
        name.starts_with(base)
    }

    pub(super) fn rv_joined(mut base: PathBuf, name: PathBuf) -> PathBuf {
        if !name.as_os_str().is_empty() {
            base.push(name);
        }
        base
    }

    pub(super) fn rv_deliver(
        source: Source,
        kind: String,
        names: RvList<PathBuf>,
        message: String,
    ) {
        if kind == "rescan" {
            source.stale.store(true, Ordering::Release);
        }
        source.events.push(Change {
            p_kind: kind,
            p_paths: rustv_std::RvList::from_shared(names.into_shared()),
            p_message: message,
        });
    }

    // Poll the cancellation socket alongside inotify. A single bounded
    // kernel read per turn keeps shutdown responsive during event floods.
    pub(super) fn rv_receive(source: Source) -> Result<Option<RvList<rv_Event>>, String> {
        loop {
            let mut fds = [
                PollFd::new(&source.wake, PollFlags::IN),
                PollFd::new(&source.fd, PollFlags::IN),
            ];
            match poll(&mut fds, None) {
                Err(Errno::INTR) => continue,
                Err(e) => return Err(e.to_string()),
                Ok(_) => {}
            }
            if !fds[0].revents().is_empty() || source.stopping.load(Ordering::Acquire) {
                return Ok(None);
            }
            if !fds[1].revents().contains(PollFlags::IN) {
                return Err("watch descriptor closed".into());
            }
            let mut bytes = [MaybeUninit::uninit(); 32 * 1024];
            let mut reader = inotify::Reader::new(&source.fd, &mut bytes);
            let mut events = Vec::new();
            loop {
                let item = match reader.next() {
                    Ok(event) => event,
                    Err(Errno::INTR | Errno::AGAIN) => break,
                    Err(e) => return Err(e.to_string()),
                };
                let name = item
                    .file_name()
                    .map(|s| PathBuf::from(OsStr::from_bytes(s.to_bytes())))
                    .unwrap_or_default();
                events.push(rv_Event(
                    item.wd() as u64,
                    item.events().bits() as u64,
                    item.cookie() as u64,
                    name,
                ));
                if reader.is_buffer_empty() {
                    break;
                }
            }
            if !events.is_empty() {
                return Ok(Some(RvList::new(events)));
            }
        }
    }
}
