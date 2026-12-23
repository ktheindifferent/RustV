// SPDX-License-Identifier: GPL-3.0-only
//! The RustV storage module validates names and budgets, reads and writes
//! save files and applies each operation under a host-provided lock.
use crate::json_scan::rustv as rules;
use rustv_std::{worker, RvList};
use std::sync::{LazyLock, Mutex};

pub type Save = rules::rv_Save;
type Tables = rules::rv__Saves;
type Slots = rules::rv__Slots;
const MAX_DATA: usize = 128 * 1024;

#[cfg(target_family = "wasm")]
pub(crate) type Saves =
    std::collections::BTreeMap<String, std::collections::BTreeMap<String, String>>;

struct Session {
    saves: Tables,
    persistent: bool,
    changed: bool,
}

static SESSION: LazyLock<Mutex<Session>> = LazyLock::new(|| {
    Mutex::new(Session {
        saves: Tables::new(),
        persistent: false,
        changed: false,
    })
});

#[cfg(target_family = "wasm")]
pub(crate) fn restore(snapshot: Option<&str>) -> bool {
    // Keep damaged data untouched. Start a temporary session and let the
    // player warn the user instead of overwriting it with a new game.
    let saves = snapshot
        .filter(|s| s.len() <= MAX_DATA * 6 + 16 * 1024)
        .and_then(|s| rules::rv__restore(s.to_owned(), None).ok());
    let Ok(mut session) = SESSION.lock() else {
        return false;
    };
    let restored = snapshot.is_none() || saves.is_some();
    *session = Session {
        persistent: saves.is_some(),
        saves: saves.unwrap_or_else(Tables::new),
        changed: false,
    };
    restored
}

#[cfg(target_family = "wasm")]
pub(crate) fn take_changes() -> Option<Saves> {
    let mut state = SESSION.lock().ok()?;
    if state.persistent && std::mem::take(&mut state.changed) {
        Some(
            state
                .saves
                .pairs()
                .map(|(app, slots)| (app, slots.into_map()))
                .collect(),
        )
    } else {
        None
    }
}

pub(crate) fn rv_session_backed() -> bool {
    SESSION.lock().is_ok_and(|state| state.persistent)
}

pub(crate) fn rv_disk_host() -> bool {
    cfg!(any(unix, windows))
}

pub(crate) fn rv_assigned(name: String) -> bool {
    std::env::var_os(name).is_some()
}

#[cfg(any(unix, windows))]
fn directory() -> std::io::Result<std::path::PathBuf> {
    use std::{env, io, path::PathBuf};
    let base = if let Some(value) = env::var_os("RUSTV_STORAGE_DIR") {
        PathBuf::from(value)
    } else {
        #[cfg(target_os = "macos")]
        {
            let home = env::var_os("HOME").ok_or_else(|| io::Error::other("missing HOME"))?;
            PathBuf::from(home).join("Library/Application Support")
        }
        #[cfg(not(target_os = "macos"))]
        super::private_state::data_home()?
    };
    if !base.is_absolute() {
        return Err(io::Error::other(
            "storage requires an absolute data directory",
        ));
    }
    let root = base.join("rustv-saves");
    super::private_state::directory(&root)?;
    Ok(root)
}

#[cfg(any(unix, windows))]
fn on_disk<T: Clone>(
    app: String,
    operation: impl Fn(Slots) -> Result<(T, Option<Slots>), String>,
) -> Result<T, String> {
    use super::private_state::{lockfile, publish, read_regular};
    use std::io;
    let problem = |e: io::Error| format!("storage for {app}: {e}");
    let root = directory().map_err(problem)?;
    let lock = lockfile(root.join(format!("app-{app}.lock"))).map_err(problem)?;
    lock.lock().map_err(problem)?;
    let path = root.join(format!("app-{app}.json"));
    // JSON may expand a control character to a six-byte escape.
    let saves = match read_regular(&path, MAX_DATA * 6 + 2048) {
        Ok(bytes) => {
            let input =
                String::from_utf8(bytes).map_err(|_| format!("invalid saved data for {app}"))?;
            rules::rv__restore(input, Some(app.clone()))?
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => Tables::new(),
        Err(e) => return Err(problem(e)),
    };
    let (value, next) = rules::rv__update(app.clone(), saves, operation)?;
    if let Some(replacement) = next {
        let data = rules::rv__save_file(replacement, app.clone());
        publish(&path, data.as_bytes()).map_err(problem)?;
    }
    Ok(value)
}

pub(crate) fn rv_locked<T: Clone>(
    app: String,
    operation: impl Fn(Slots) -> Result<(T, Option<Slots>), String>,
) -> Result<T, String> {
    #[cfg(any(unix, windows))]
    if rules::rv__use_disk() {
        return on_disk(app, operation);
    }
    let mut session = SESSION.lock().map_err(|_| "storage unavailable")?;
    let (value, next) = rules::rv__update(app, session.saves.clone(), operation)?;
    if let Some(replacement) = next {
        session.saves = replacement;
        session.changed = true;
    }
    Ok(value)
}

pub async fn rv_persistent() -> bool {
    rules::rv_persistent()
}

pub async fn rv_load(app: String, key: String) -> Result<Option<String>, String> {
    worker(move || rules::rv_load(app, key)).await
}

pub async fn rv_keys(app: String) -> Result<RvList<String>, String> {
    worker(move || rules::rv__list_slots(app).map(|keys| RvList::from_shared(keys.into_shared())))
        .await
}

pub async fn rv_save(app: String, key: String, value: String) -> Result<(), String> {
    worker(move || rules::rv_save(app, key, value)).await
}

pub async fn rv_remove(app: String, key: String) -> Result<bool, String> {
    worker(move || rules::rv_remove(app, key)).await
}

pub async fn rv_best(app: String, key: String, score: u64) -> Result<u64, String> {
    worker(move || rules::rv_best(app, key, score)).await
}

pub async fn rv_load_versioned(
    app: String,
    key: String,
    supported: u64,
) -> Result<Option<Save>, String> {
    worker(move || rules::rv_load_versioned(app, key, supported)).await
}

pub async fn rv_save_versioned(
    app: String,
    key: String,
    version: u64,
    data: String,
) -> Result<(), String> {
    worker(move || rules::rv_save_versioned(app, key, version, data)).await
}
