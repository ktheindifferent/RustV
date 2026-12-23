// SPDX-License-Identifier: GPL-3.0-only
//! Native filesystem notifications for dynamically reconciled watch roots.
use notify::{event::ModifyKind, EventKind, RecommendedWatcher, RecursiveMode, Watcher as _};
use rustv_std::RvList;
use std::{
    collections::BTreeMap,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Duration,
};

mod queue {
    include!("watch_events.rs");
}
pub use queue::Change;
use queue::Events;

impl Change {
    fn from_event(event: notify::Result<notify::Event>) -> Option<Self> {
        let event = match event {
            Ok(event) if event.need_rescan() => {
                return Some(Self::rescan("platform requested a rescan".into()))
            }
            Ok(event) => event,
            Err(error) => return Some(Self::rescan(error.to_string())),
        };
        let kind = match event.kind {
            EventKind::Access(_) => return None,
            EventKind::Create(_) => "create",
            EventKind::Modify(ModifyKind::Name(_)) => "rename",
            EventKind::Modify(_) => "modify",
            EventKind::Remove(_) => "remove",
            _ => "other",
        };
        Some(Self {
            p_kind: kind.into(),
            p_paths: RvList::from_vec(event.paths),
            p_message: String::new(),
        })
    }
}

struct WatchState {
    watcher: RecommendedWatcher,
    paths: BTreeMap<PathBuf, bool>,
}
#[derive(Clone)]
pub struct Watcher {
    state: Arc<Mutex<WatchState>>,
    events: Arc<Events>,
}
pub async fn rv_watcher() -> Result<Watcher, String> {
    let events = Arc::new(Events::default());
    let signal = events.clone();
    let watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
        if let Some(change) = Change::from_event(event) {
            signal.push(change);
        }
    })
    .map_err(|e| e.to_string())?;
    Ok(Watcher {
        state: Arc::new(Mutex::new(WatchState {
            watcher,
            paths: BTreeMap::new(),
        })),
        events,
    })
}

#[allow(unused, nonstandard_style)]
mod roots {
    use super::host;
    use crate as rustv_modules;
    use rustv_std::prelude::*;
    include!(concat!(env!("RUSTV_CORE_DIR"), "/fs.rs"));
}
pub use roots::rv_watch_paths;

mod host {
    use super::*;
    use rustv_std::RvMap;

    pub(super) async fn rv_install(
        w: Watcher,
        roots: RvMap<PathBuf, bool>,
    ) -> Result<bool, String> {
        let desired = roots.into_map();
        let mut state = w.state.lock().unwrap();
        let removed: Vec<_> = state
            .paths
            .iter()
            .filter(|(p, v)| desired.get(*p) != Some(*v))
            .map(|(p, _)| p.clone())
            .collect();
        for path in removed {
            let _ = state.watcher.unwatch(&path);
            state.paths.remove(&path);
        }
        for (path, recurse) in desired {
            if state.paths.contains_key(&path) {
                continue;
            }
            state
                .watcher
                .watch(
                    &path,
                    if recurse {
                        RecursiveMode::Recursive
                    } else {
                        RecursiveMode::NonRecursive
                    },
                )
                .map_err(|e| e.to_string())?;
            state.paths.insert(path, recurse);
        }
        Ok(!state.paths.is_empty())
    }
}

pub async fn rv_watch_change(w: Watcher, milliseconds: u64) -> bool {
    tokio::time::timeout(Duration::from_millis(milliseconds), w.events.take(true))
        .await
        .is_ok()
}

pub async fn rv_watch_next(w: Watcher, milliseconds: u64) -> Option<Change> {
    tokio::time::timeout(Duration::from_millis(milliseconds), w.events.take(false))
        .await
        .ok()
}
