// SPDX-License-Identifier: GPL-3.0-only
//! An open reader can briefly prevent replacement on Windows. Conversely,
//! opening the path can fail while the old file is pending deletion.
//! Retry the handle operation only, never a partial read or write.
use std::io;

#[cfg(any(windows, test))]
fn retry_windows<T>(
    mut operation: impl FnMut() -> io::Result<T>,
    mut delay: impl FnMut(u64),
) -> io::Result<T> {
    for ms in [1, 2, 4, 8, 16, 32, 64, 128] {
        match operation() {
            // Access denied, sharing violation, lock violation, delete pending.
            Err(e) if matches!(e.raw_os_error(), Some(5 | 32 | 33 | 303)) => delay(ms),
            result => return result,
        }
    }
    operation()
}

#[cfg(windows)]
pub(crate) fn access<T>(operation: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    retry_windows(operation, |ms| {
        std::thread::sleep(std::time::Duration::from_millis(ms))
    })
}

#[cfg(not(windows))]
pub(crate) fn access<T>(operation: impl FnOnce() -> io::Result<T>) -> io::Result<T> {
    operation()
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sharing_errors_do_not_end_the_session() {
        let mut errors = [5, 32, 33, 303].into_iter();
        let mut delays = Vec::new();
        let value = retry_windows(
            || match errors.next() {
                Some(code) => Err(io::Error::from_raw_os_error(code)),
                None => Ok(7),
            },
            |ms| delays.push(ms),
        ).unwrap();
        assert_eq!(value, 7);
        assert_eq!(delays, [1, 2, 4, 8]);
    }

    #[test]
    fn failure_is_bounded_and_preserves_the_last_error() {
        let mut waited = 0;
        let mut count = 0;
        let error = retry_windows(
            || {
                count += 1;
                Err::<(), _>(io::Error::from_raw_os_error(if count <= 8 { 32 } else { 5 }))
            },
            |ms| waited += ms,
        ).unwrap_err();
        assert_eq!((count, waited, error.raw_os_error()), (9, 255, Some(5)));
        let other = retry_windows(
            || Err::<(), _>(io::Error::from_raw_os_error(2)),
            |_| panic!("retried missing file"),
        ).unwrap_err();
        assert_eq!(other.raw_os_error(), Some(2));
        assert_eq!(access(|| Ok(10)).unwrap(), 10);
    }

    #[cfg(windows)]
    #[test]
    fn replace_after_releasing_an_open_reader() {
        use std::fs::{self, OpenOptions};
        use std::os::windows::fs::OpenOptionsExt;
        let dir = std::env::temp_dir().join(format!("rustv-snapshot-test-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let target = dir.join("live.json");
        let next = dir.join("next.json");
        fs::write(&target, b"old").unwrap();
        fs::write(&next, b"new").unwrap();
        // FILE_SHARE_READ | FILE_SHARE_WRITE deliberately omits FILE_SHARE_DELETE.
        let mut reader = Some(OpenOptions::new().read(true).share_mode(3).open(&target).unwrap());
        retry_windows(
            || fs::rename(&next, &target),
            |_| {
                assert_eq!(fs::read(&target).unwrap(), b"old");
                drop(reader.take().unwrap());
            },
        ).unwrap();
        assert!(reader.is_none());
        assert_eq!(fs::read(&target).unwrap(), b"new");
        fs::remove_file(target).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
