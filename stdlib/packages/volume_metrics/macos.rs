// SPDX-License-Identifier: GPL-3.0-only
use super::{candidates, rustv, Listing};
use std::{ffi::OsString, io, mem, os::unix::ffi::OsStringExt, path::PathBuf, ptr};

fn field<const N: usize>(value: &[libc::c_char; N]) -> Option<Vec<u8>> {
    let end = value.iter().position(|&byte| byte == 0)?;
    (end > 0).then(|| value[..end].iter().map(|&byte| byte as u8).collect())
}

pub(super) fn list() -> Result<Listing, String> {
    // Use cached mount information. No capacity requests are made here.
    // SAFETY: a null buffer requests only the count.
    let count = unsafe { libc::getfsstat(ptr::null_mut(), 0, libc::MNT_NOWAIT) };
    if count < 0 {
        return Err(io::Error::last_os_error().to_string());
    }
    if count > 4096 {
        return Err("mount table exceeds the local volume limit".into());
    }
    // SAFETY: statfs consists entirely of integer fields and arrays.
    let mut rows = vec![unsafe { mem::zeroed::<libc::statfs>() }; count as usize + 1];
    let bytes = mem::size_of_val(rows.as_slice()) as libc::c_int;
    // SAFETY: rows is aligned and owns bytes of writable storage.
    let n = unsafe { libc::getfsstat(rows.as_mut_ptr(), bytes, libc::MNT_NOWAIT) };
    if n < 0 {
        return Err(io::Error::last_os_error().to_string());
    }
    if n as usize >= rows.len() {
        return Err("mount table grew during enumeration".into());
    }
    let mut mounts = Vec::with_capacity(n as usize);
    for row in &rows[..n as usize] {
        let root = field(&row.f_mntonname).ok_or("invalid mount path")?;
        let root = PathBuf::from(OsString::from_vec(root));
        let kind = field(&row.f_fstypename).and_then(|raw| String::from_utf8(raw).ok());
        mounts.push(rustv::rv__VolumeRoot {
            p_absolute: root.is_absolute(),
            p_target: root,
            p_kind: kind,
            p_local: row.f_flags & (libc::MNT_LOCAL as u32) != 0,
        });
    }
    candidates(mounts, true)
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
