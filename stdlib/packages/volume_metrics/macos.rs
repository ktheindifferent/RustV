// SPDX-License-Identifier: GPL-3.0-only
use super::{listing, rustv, Listing};
use std::sync::Arc;
use std::{ffi::OsString, io, mem, os::unix::ffi::OsStringExt, path::PathBuf, ptr};

fn field<const N: usize>(value: &[libc::c_char; N]) -> Option<Vec<u8>> {
    let end = rustv::rv__volume_field(N as u64, |i| u64::from(value[i as usize] as u8))?;
    Some(value[..end as usize].iter().map(|&byte| byte as u8).collect())
}

pub(super) fn list() -> Result<Listing, String> {
    // Use cached mount information. No capacity requests are made here.
    // SAFETY: a null buffer requests only the count.
    let count = unsafe { libc::getfsstat(ptr::null_mut(), 0, libc::MNT_NOWAIT) };
    if count < 0 {
        return Err(io::Error::last_os_error().to_string());
    }
    rustv::rv__volume_table(count as u64, snapshot, |rows, i| {
        let row = &rows[i as usize];
        let root = field(&row.f_mntonname).ok_or("invalid mount path")?;
        let root = PathBuf::from(OsString::from_vec(root));
        let kind = field(&row.f_fstypename).and_then(|raw| String::from_utf8(raw).ok());
        Ok(rustv::rv__VolumeRoot {
            p_absolute: root.is_absolute(),
            p_target: root,
            p_kind: kind,
            p_local: row.f_flags & (libc::MNT_LOCAL as u32) != 0,
        })
    }).map(listing)
}

fn snapshot(capacity: u64) -> Result<(Arc<Vec<libc::statfs>>, u64), String> {
    // SAFETY: statfs consists entirely of integer fields and arrays.
    let mut rows = vec![unsafe { mem::zeroed::<libc::statfs>() }; capacity as usize];
    let bytes = libc::c_int::try_from(mem::size_of_val(rows.as_slice()))
        .map_err(|_| "mount table exceeds the local volume limit")?;
    // SAFETY: rows is aligned and owns bytes of writable storage.
    let n = unsafe { libc::getfsstat(rows.as_mut_ptr(), bytes, libc::MNT_NOWAIT) };
    if n < 0 {
        return Err(io::Error::last_os_error().to_string());
    }
    Ok((Arc::new(rows), n as u64))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_names_need_a_terminator_and_keep_non_unicode_bytes() {
        assert_eq!(field(&[47, -1, 0, 65]), Some(vec![47, 255]));
        assert_eq!(field(&[0, 47]), None);
        assert_eq!(field(&[47]), None);
    }
}
