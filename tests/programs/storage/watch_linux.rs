// SPDX-License-Identifier: GPL-3.0-only
//! Live edits through the public filesystem API and native path values.
#![cfg(any(target_os = "linux", target_os = "android"))]

use rustv_modules::fs::{
    rv_temporary, rv_watch_change, rv_watch_next, rv_watch_paths, rv_watcher, Change, Watcher,
};
use rustv_std::{block_on, RvList};
use std::{
    ffi::OsStr,
    fs,
    os::unix::{ffi::OsStrExt, fs::symlink},
    path::{Path, PathBuf},
};

fn paths(items: &[&Path]) -> RvList<PathBuf> {
    RvList::from_vec(items.iter().map(|name| name.to_path_buf()).collect())
}

async fn next(w: &Watcher, name: &Path) -> Change {
    for _ in 0..32 {
        let Some(change) = rv_watch_next(w.clone(), 3000).await else {
            break;
        };
        assert_ne!(change.p_kind, "rescan", "{}", change.p_message);
        if change.p_paths.as_slice().iter().any(|p| p == name) {
            return change;
        }
    }
    panic!("missing notification for {name:?}");
}

#[test]
fn update_recursion_and_follow_directory_moves() {
    block_on(async {
        let temp = rv_temporary().await.unwrap();
        let tree = temp.p_path.join("tree");
        let old = tree.join("old");
        let away = temp.p_path.join("outside");
        fs::create_dir_all(&old).unwrap();
        fs::create_dir(&away).unwrap();
        symlink(&away, tree.join("link")).unwrap();

        let w = rv_watcher().await.unwrap();
        assert!(rv_watch_paths(w.clone(), paths(&[&tree]), paths(&[]))
            .await
            .unwrap());
        let raw = old.join(OsStr::from_bytes(b"raw-\xff"));
        fs::write(&raw, b"first").unwrap();
        next(&w, &raw).await;
        rv_watch_change(w.clone(), 20).await;
        fs::read(&raw).unwrap();
        fs::write(away.join("hidden"), b"do not follow links").unwrap();
        assert!(!rv_watch_change(w.clone(), 50).await);

        let new = tree.join("new");
        fs::create_dir(&new).unwrap();
        assert_eq!(next(&w, &new).await.p_kind, "create");
        let leaf = new.join("item");
        fs::write(&leaf, b"added").unwrap();
        next(&w, &leaf).await;

        let renamed = tree.join("renamed");
        fs::rename(&new, &renamed).unwrap();
        let event = next(&w, &renamed).await;
        assert_eq!(event.p_kind, "rename");
        assert_eq!(event.p_paths.as_slice(), [new, renamed.clone()]);
        let file = renamed.join("item");
        fs::write(&file, b"updated").unwrap();
        next(&w, &file).await;

        let moved = away.join("moved");
        fs::rename(&renamed, &moved).unwrap();
        next(&w, &renamed).await;
        rv_watch_change(w.clone(), 20).await;
        fs::write(moved.join("item"), b"quiet").unwrap();
        assert!(!rv_watch_change(w.clone(), 50).await);

        fs::create_dir(moved.join("nested")).unwrap();
        fs::rename(&moved, &renamed).unwrap();
        next(&w, &renamed).await;
        let leaf = renamed.join("nested/data");
        fs::write(&leaf, b"back").unwrap();
        next(&w, &leaf).await;

        // A rejected replacement must leave the current subscription live.
        let missing = temp.p_path.join("missing");
        assert!(
            rv_watch_paths(w.clone(), paths(&[&away, &missing]), paths(&[]))
                .await
                .is_err()
        );
        fs::remove_file(&raw).unwrap();
        assert_eq!(next(&w, &raw).await.p_kind, "remove");
        assert!(rv_watch_paths(w.clone(), paths(&[]), paths(&[&tree]))
            .await
            .unwrap());
        rv_watch_change(w.clone(), 20).await;
        fs::write(&leaf, b"quiet").unwrap();
        assert!(!rv_watch_change(w.clone(), 50).await);
        assert!(!rv_watch_paths(w, paths(&[]), paths(&[])).await.unwrap());
    });
}
