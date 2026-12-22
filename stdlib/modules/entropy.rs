// SPDX-License-Identifier: GPL-3.0-only
//! Platform calls for native random values. No seeded or time-based fallback.
use std::io;

#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) fn fill(buffer: &mut [u8]) -> io::Result<()> {
    use rustix::rand::{getrandom, GetRandomFlags};
    use std::io::Read;

    struct Kernel;
    impl Read for Kernel {
        fn read(&mut self, dst: &mut [u8]) -> io::Result<usize> {
            Ok(getrandom(dst, GetRandomFlags::empty())?)
        }
    }
    // Large requests can be interrupted after a partial read.
    Kernel.read_exact(buffer)
}

#[cfg(target_os = "macos")]
pub(crate) fn fill(buffer: &mut [u8]) -> io::Result<()> {
    use std::ffi::c_void;
    unsafe extern "C" {
        fn getentropy(buffer: *mut c_void, length: usize) -> std::ffi::c_int;
    }
    for block in buffer.chunks_mut(256) {
        // SAFETY: getentropy fills at most 256 bytes synchronously.
        // The exclusive slice remains live for the entire call.
        if unsafe { getentropy(block.as_mut_ptr().cast(), block.len()) } != 0 {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(())
}

#[cfg(windows)]
pub(crate) fn fill(buffer: &mut [u8]) -> io::Result<()> {
    use windows_sys::Win32::Security::Cryptography::{
        BCryptGenRandom, BCRYPT_USE_SYSTEM_PREFERRED_RNG,
    };
    let size = u32::try_from(buffer.len()).map_err(|_| io::ErrorKind::InvalidInput)?;
    // SAFETY: the preferred system provider takes a null algorithm
    // handle. The slice provides exactly size writable bytes.
    let status = unsafe {
        BCryptGenRandom(
            std::ptr::null_mut(),
            buffer.as_mut_ptr(),
            size,
            BCRYPT_USE_SYSTEM_PREFERRED_RNG,
        )
    };
    if status < 0 {
        return Err(io::Error::other(format!(
            "BCryptGenRandom status {status:#x}"
        )));
    }
    Ok(())
}

#[cfg(all(
    unix,
    not(any(target_os = "linux", target_os = "android", target_os = "macos"))
))]
pub(crate) fn fill(buffer: &mut [u8]) -> io::Result<()> {
    use std::io::Read;
    std::fs::File::open("/dev/urandom")?.read_exact(buffer)
}
