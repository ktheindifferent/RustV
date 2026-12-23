// SPDX-License-Identifier: GPL-3.0-only
// Bounded event delivery shared by individual and coalescing readers.
use rustv_std::RvList;
use std::{collections::VecDeque, path::PathBuf, sync::Mutex};
use tokio::sync::Notify;

#[derive(Clone)]
pub struct Change {
    pub p_kind: String,
    pub p_paths: RvList<PathBuf>,
    pub p_message: String,
}

impl Change {
    pub(crate) fn rescan(message: String) -> Self {
        Self {
            p_kind: "rescan".into(),
            p_paths: RvList::from_vec(Vec::new()),
            p_message: message,
        }
    }
}

#[derive(Default)]
pub(crate) struct Events {
    queue: Mutex<VecDeque<Change>>,
    ready: Notify,
}

impl Events {
    pub(crate) fn push(&self, event: Change) {
        let mut queue = self.queue.lock().unwrap();
        if queue.len() == 256 {
            queue.clear();
            queue.push_back(Change::rescan("file event queue overflow".into()));
        } else {
            queue.push_back(event);
        }
        drop(queue);
        self.ready.notify_one();
    }

    pub(crate) async fn take(&self, coalesce: bool) -> Change {
        loop {
            {
                let mut queue = self.queue.lock().unwrap();
                if let Some(first) = queue.pop_front() {
                    if coalesce {
                        queue.clear();
                    } else if !queue.is_empty() {
                        self.ready.notify_one();
                    }
                    return first;
                }
            }
            self.ready.notified().await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slow_consumer_gets_a_rescan_before_subsequent_edits() {
        let events = Events::default();
        let edited = || Change {
            p_kind: "create".into(),
            p_paths: RvList::from_vec(vec!["app.rv".into()]),
            p_message: String::new(),
        };
        for _ in 0..258 {
            events.push(edited());
        }
        rustv_std::block_on(async {
            let first = events.take(false).await;
            assert_eq!(first.p_kind, "rescan");
            assert!(first.p_message.contains("overflow"));
            let second = events.take(false).await;
            assert_eq!(second.p_kind, "create");
            assert_eq!(second.p_paths.len(), 1);
            assert!(events.queue.lock().unwrap().is_empty());
            events.push(edited());
            events.push(edited());
            events.take(true).await;
            assert!(events.queue.lock().unwrap().is_empty());
        });
    }
}
