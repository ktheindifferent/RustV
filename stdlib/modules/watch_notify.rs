// SPDX-License-Identifier: GPL-3.0-only
//! Native file notifications for platforms that still use notify.
use super::*;
use notify::{event::ModifyKind, EventKind, RecommendedWatcher, RecursiveMode, Watcher as _};
use rustv_std::RvList;
use std::collections::BTreeMap;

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

pub(super) struct State {
    watcher: RecommendedWatcher,
    paths: BTreeMap<PathBuf, bool>,
}

impl State {
    pub(super) fn new(signal: Arc<Events>) -> Result<Self, String> {
        let watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
            if let Some(change) = Change::from_event(event) {
                signal.push(change);
            }
        })
        .map_err(|e| e.to_string())?;
        Ok(Self {
            watcher,
            paths: BTreeMap::new(),
        })
    }
    pub(super) fn install(&mut self, desired: BTreeMap<PathBuf, bool>) -> Result<bool, String> {
        let removed: Vec<_> = self
            .paths
            .iter()
            .filter(|(p, v)| desired.get(*p) != Some(*v))
            .map(|(p, _)| p.clone())
            .collect();
        for path in removed {
            let _ = self.watcher.unwatch(&path);
            self.paths.remove(&path);
        }
        for (path, recurse) in desired {
            if self.paths.contains_key(&path) {
                continue;
            }
            self.watcher
                .watch(
                    &path,
                    if recurse {
                        RecursiveMode::Recursive
                    } else {
                        RecursiveMode::NonRecursive
                    },
                )
                .map_err(|e| e.to_string())?;
            self.paths.insert(path, recurse);
        }
        Ok(!self.paths.is_empty())
    }
}
