// SPDX-License-Identifier: GPL-3.0-only
//! One borrowed file or pipe. The RustV collector owns sizing and retries.
use super::rustv;
use std::io;

// Supply one read at a time to the same RustV loop as buffered streams.
// A temporary BufReader could consume bytes beyond the requested prefix.
// Retain the OS error so detailed file operations can report its cause.
#[doc(hidden)]
pub fn read_prefix(
    input: impl io::Read,
    limit: u64,
    output: &mut Vec<u8>,
) -> io::Result<u64> {
    read_parts(input, limit, output, |_| None)
}

// An early boundary can discard part of a block. Use this only for a
// disposable stream, never when the caller needs to resume after a line.
pub(crate) fn read_parts(
    mut input: impl io::Read,
    limit: u64,
    output: &mut Vec<u8>,
    finish: impl Fn(&[u8]) -> Option<usize>,
) -> io::Result<u64> {
    let mut block = [0u8; 8192];
    let mut cause = None;
    let result = rustv::rv__collect_parts(limit, block.len() as u64, |size| {
        let window = &mut block[..size as usize];
        match input.read(window) {
            Ok(n) => {
                let Some(data) = window.get(..n) else {
                    return Ok(Some(rustv::rv__InputChunk(n as u64, false)));
                };
                let end = finish(data);
                let kept = &data[..end.unwrap_or(n)];
                if output.try_reserve(kept.len()).is_err() {
                    cause = Some(io::ErrorKind::OutOfMemory.into());
                    return Err(String::new());
                }
                output.extend_from_slice(kept);
                Ok(Some(rustv::rv__InputChunk(kept.len() as u64, end.is_some())))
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
