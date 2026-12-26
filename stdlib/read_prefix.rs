// SPDX-License-Identifier: GPL-3.0-only
//! One borrowed file or pipe. The RustV collector owns sizing and retries.
use super::rustv;
use std::io;

// Supply one read at a time to the same RustV loop as buffered streams.
// A temporary BufReader could consume bytes beyond the requested prefix.
// Retain the OS error so detailed file operations can report its cause.
pub(crate) fn read_prefix(
    mut input: impl io::Read,
    limit: u64,
    output: &mut Vec<u8>,
) -> io::Result<u64> {
    let mut block = [0u8; 8192];
    let mut cause = None;
    let result = rustv::rv__collect_input(limit, block.len() as u64, false, |size| {
        let window = &mut block[..size as usize];
        match input.read(window) {
            Ok(n) => {
                // The collector rejects a count outside the requested window.
                if let Some(data) = window.get(..n) {
                    if output.try_reserve(n).is_err() {
                        cause = Some(io::ErrorKind::OutOfMemory.into());
                        return Err(String::new());
                    }
                    output.extend_from_slice(data);
                }
                Ok(Some(n as u64))
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => Ok(None),
            Err(error) => {
                cause = Some(error);
                Err(String::new())
            }
        }
    });
    result.map_err(|message| cause.unwrap_or_else(|| io::Error::other(message)))
}
