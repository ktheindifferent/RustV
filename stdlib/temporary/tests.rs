// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use std::fs;

fn scratch() -> Entry {
    Entry::directory(&std::env::temp_dir(), "rustv-test-").unwrap()
}

#[test]
fn collision_retries_with_fresh_bytes_and_preserves_the_first_file() {
    let parent = scratch();
    let existing = parent.path().join("item-00000000000000000000000000000001");
    fs::write(&existing, b"keep").unwrap();
    let mut draws = 0;
    let temp = id::rv_temporary(
        parent.path().to_owned(),
        "item-".into(),
        "".into(),
        false,
        || {
            draws += 1;
            Ok((0, draws))
        },
        |path| match File::create_new(path) {
            Ok(file) => Ok(Some(Arc::new(file))),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Ok(None),
            Err(e) => Err(e.to_string()),
        },
    )
    .unwrap();
    assert_eq!(draws, 2);
    let created = parent.path().join("item-00000000000000000000000000000002");
    assert_eq!(temp.p_name, created);
    assert!(created.is_file());
    id::rv_discard(temp).unwrap();
    assert!(!created.exists());
    assert_eq!(fs::read(existing).unwrap(), b"keep");
}

#[test]
fn retries_only_collisions_and_stops_when_full() {
    let parent = scratch();
    let mut attempts = 0;
    let result = id::rv_temporary(
        parent.path().to_owned(),
        "".into(),
        "".into(),
        true,
        || Ok((u64::MAX, 0)),
        |name| {
            assert_eq!(name, parent.path().join("ffffffffffffffff0000000000000000"));
            attempts += 1;
            Ok(None)
        },
    );
    assert_eq!(result.err().unwrap(), "too many temporary name collisions");
    assert_eq!(attempts, 128);
    let result = id::rv_temporary(
        parent.path().to_owned(),
        "".into(),
        "".into(),
        false,
        || Err("entropy unavailable".into()),
        |_| panic!("must stop before creation"),
    );
    assert_eq!(result.err().unwrap(), "entropy unavailable");
    let mut calls = 0;
    let error = Entry::create(parent.path(), "", "", false, |_| {
        calls += 1;
        Err(io::ErrorKind::PermissionDenied.into())
    });
    assert_eq!(calls, 1);
    assert_eq!(error.err().unwrap().kind(), io::ErrorKind::PermissionDenied);
    assert!(parent.path().read_dir().unwrap().next().is_none());
}

#[test]
fn name_must_remain_one_component() {
    let parent = scratch();
    for prefix in ["../", "..\\", "x:y", "x\0y"] {
        let result = Entry::create(parent.path(), prefix, "", false, |_| panic!("bad prefix"));
        assert!(result.is_err());
        let result = Entry::create(parent.path(), "", prefix, true, |_| panic!("bad suffix"));
        assert!(result.is_err());
    }
}

#[test]
fn staging_suffix_survives_publication_or_cleanup() {
    let parent = scratch();
    let stage = Entry::directory_with_suffix(parent.path(), ".gitbox-clone-", ".partial").unwrap();
    let path = stage.path().to_owned();
    let name = path.file_name().unwrap().to_str().unwrap();
    assert!(name.starts_with(".gitbox-clone-") && name.ends_with(".partial"));
    let target = parent.path().join("checkout");
    fs::rename(&path, &target).unwrap();
    fs::create_dir(&path).unwrap();
    drop(stage);
    assert!(target.is_dir());
    assert!(path.is_dir());
}

#[test]
fn failure_to_capture_identity_never_enables_cleanup() {
    let parent = scratch();
    let mut path = PathBuf::new();
    let result = Entry::create(parent.path(), "", "", true, |name| {
        path = name.to_owned();
        File::create_new(name).map(Some)
    });
    assert!(result.is_err());
    assert!(path.is_file());
}

#[test]
fn identity_follows_a_hard_link_but_owns_only_the_original_name() {
    let holding = scratch();
    let file = Entry::file(holding.path()).unwrap();
    let original = file.path().to_owned();
    let alias = holding.path().join("alias");
    fs::hard_link(&original, &alias).unwrap();
    assert!(file.matches(&alias).unwrap());
    assert!(id::rv_capture(original.clone(), true).is_err());
    assert!(id::rv_capture(holding.path().to_owned(), false).is_err());
    file.close().unwrap();
    assert!(!original.exists());
    assert!(alias.is_file());
}

#[test]
fn ownership_requires_the_entire_identifier_and_a_live_path() {
    let directory = scratch();
    let original = directory.path().to_owned();
    let identity = &directory.0.as_ref().unwrap().p_original;
    assert!(id::rv_owned(identity.clone(), original.clone()));
    assert!(!id::rv_owned(identity.clone(), original.join("missing")));
    for field in 0..4 {
        let mut changed = identity.clone();
        let info = &mut changed.p_info;
        match field {
            0 => info.p_volume ^= 1,
            1 => info.p_low ^= 1,
            2 => info.p_high ^= 1,
            _ => info.p_wide = !info.p_wide,
        }
        assert!(!id::rv_owned(changed, original.clone()));
    }
}

#[cfg(unix)]
#[test]
fn parent_need_not_be_utf8() {
    use std::os::unix::ffi::OsStrExt;
    let root = scratch();
    let raw = root.path().join(std::ffi::OsStr::from_bytes(b"a\xff"));
    // Even a filesystem that rejects the name must receive its exact bytes.
    let mut observed = None;
    let result = Entry::create(&raw, "", "", false, |path| {
        observed = path.parent().map(Path::to_owned);
        Err(io::ErrorKind::PermissionDenied.into())
    });
    assert!(result.is_err());
    assert_eq!(observed.as_ref(), Some(&raw));

    let parent = match fs::create_dir(&raw) {
        Ok(()) => raw,
        Err(e) => {
            // Some macOS volumes only accept well-formed UTF-8.
            use rustix::io::Errno;
            assert_eq!(Errno::from_io_error(&e), Some(Errno::ILSEQ));
            let unicode = root.path().join("雪");
            fs::create_dir(&unicode).unwrap();
            unicode
        }
    };
    let file = Entry::file(&parent).unwrap();
    assert_eq!(file.path().parent(), Some(parent.as_path()));
    file.close().unwrap();
    assert!(parent.read_dir().unwrap().next().is_none());
}
