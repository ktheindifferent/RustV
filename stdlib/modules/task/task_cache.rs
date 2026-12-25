// SPDX-License-Identifier: GPL-3.0-only
//! The RustV state transitions run synchronously under one mutex. Separate
//! payload slots preserve unconstrained Rust values and allow a displaced
//! value to be dropped after releasing the lock.
use rustv_std::RvList;
use std::sync::{Arc, Mutex};

#[allow(unused, nonstandard_style)]
#[forbid(unsafe_code)]
pub(crate) mod state {
    include!(concat!(env!("RUSTV_CORE_DIR"), "/task_state.rs"));
}

struct Entries<T> {
    index: Option<state::rv__Cache>,
    values: Vec<Option<T>>,
}

impl<T> Entries<T> {
    // Only taken while holding the mutex. Moving the index into RustV
    // keeps the map and list uniquely held during every mutation.
    fn update(
        &mut self,
        key: String,
        change: fn(state::rv__Cache, String) -> (state::rv__Cache, u64),
    ) -> Option<usize> {
        let (next, id) = change(self.index.take().unwrap(), key);
        self.index = Some(next);
        id.checked_sub(1).map(|i| i as usize)
    }
}

pub struct Cache<T>(Arc<Mutex<Entries<T>>>);
impl<T> Clone for Cache<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
pub async fn rv_cache<T>(capacity: u64) -> Cache<T> {
    Cache(Arc::new(Mutex::new(Entries {
        index: Some(state::rv_cache(capacity)),
        values: Vec::new(),
    })))
}
pub async fn rv_cache_get<T: Clone>(cache: Cache<T>, key: String) -> Option<T> {
    let mut entries = cache.0.lock().unwrap();
    let slot = entries.update(key, state::rv_cache_get)?;
    entries.values[slot].clone()
}
pub async fn rv_cache_peek<T: Clone>(cache: Cache<T>, key: String) -> Option<T> {
    let entries = cache.0.lock().unwrap();
    let id = state::rv_cache_peek(entries.index.as_ref().unwrap().clone(), key);
    entries.values[id.checked_sub(1)? as usize].clone()
}
pub async fn rv_cache_put<T>(cache: Cache<T>, key: String, value: T) {
    let mut entries = cache.0.lock().unwrap();
    let Some(slot) = entries.update(key, state::rv_cache_put) else {
        return;
    };
    if slot == entries.values.len() {
        entries.values.push(None);
    }
    let previous = entries.values[slot].replace(value);
    drop(entries);
    drop(previous);
}
pub async fn rv_cache_keys<T>(cache: Cache<T>) -> RvList<String> {
    let entries = cache.0.lock().unwrap();
    let keys = state::rv_cache_keys(entries.index.as_ref().unwrap().clone());
    RvList::new(keys.into_vec())
}
pub async fn rv_cache_clear<T>(cache: Cache<T>) {
    let mut entries = cache.0.lock().unwrap();
    entries.index = Some(state::rv_cache_clear(entries.index.take().unwrap()));
    let values = std::mem::take(&mut entries.values);
    drop(entries);
    drop(values);
}
pub async fn rv_cache_remove<T>(cache: Cache<T>, key: String) {
    let mut entries = cache.0.lock().unwrap();
    if let Some(slot) = entries.update(key, state::rv_cache_remove) {
        let previous = entries.values[slot].take();
        drop(entries);
        drop(previous);
    }
}

#[derive(Clone)]
pub struct Signals(Arc<Mutex<Option<state::rv__Marks>>>);
impl Default for Signals {
    fn default() -> Self {
        Self(Arc::new(Mutex::new(Some(state::rv_signals()))))
    }
}
pub async fn rv_signals() -> Signals {
    Signals::default()
}
pub async fn rv_mark(signals: Signals, key: String) {
    let mut marks = signals.0.lock().unwrap();
    *marks = Some(state::rv_mark(marks.take().unwrap(), key));
}
pub async fn rv_marked(signals: Signals, key: String) -> bool {
    let marks = signals.0.lock().unwrap();
    state::rv_marked(marks.as_ref().unwrap().clone(), key)
}
pub async fn rv_take_mark(signals: Signals, key: String) -> bool {
    let mut marks = signals.0.lock().unwrap();
    let (next, found) = state::rv_take_mark(marks.take().unwrap(), key);
    *marks = Some(next);
    found
}

pub struct Slot<T>(Arc<Mutex<(u64, Option<T>)>>);
impl<T> Clone for Slot<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
#[derive(Clone)]
pub struct ReadSlot<T> {
    pub p_revision: u64,
    pub p_value: Option<T>,
}
impl<T> Default for Slot<T> {
    fn default() -> Self {
        Slot(Arc::new(Mutex::new((state::rv_slot(), None))))
    }
}
pub async fn rv_slot<T>() -> Slot<T> {
    Slot::default()
}
pub async fn rv_slot_read<T: Clone>(slot: Slot<T>) -> ReadSlot<T> {
    let current = slot.0.lock().unwrap();
    let value = state::rv_slot_read(current.0, || current.1.clone());
    ReadSlot {
        p_revision: value.p_revision,
        p_value: value.p_value,
    }
}
pub async fn rv_slot_publish<T>(slot: Slot<T>, expected: u64, value: T) -> bool {
    let mut current = slot.0.lock().unwrap();
    let Some(revision) = state::rv_slot_publish(current.0, expected) else {
        return false;
    };
    current.0 = revision;
    let previous = current.1.replace(value);
    drop(current);
    drop(previous);
    true
}
