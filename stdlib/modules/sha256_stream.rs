// SPDX-License-Identifier: GPL-3.0-only
//! Borrow the file reader's chunks for the generated SHA-256 implementation.
use super::hashes;
use std::io;

#[derive(Clone)]
pub struct Sha256(hashes::rv__Sha256);

impl Default for Sha256 {
    fn default() -> Self {
        Self(hashes::rv__sha256_start())
    }
}

impl Sha256 {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update(&mut self, data: impl AsRef<[u8]>) {
        let chunk = data.as_ref();
        self.0 = hashes::rv__sha256_feed(self.0.clone(), chunk.len() as u64, |i| {
            chunk[i as usize].into()
        });
    }

    pub fn finish(self) -> String {
        hashes::rv__sha256_hex(self.0)
    }

    pub fn into_bytes(self) -> [u8; 32] {
        hashes::rv__sha256_bytes(self.0).0
    }
}

impl io::Write for Sha256 {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.update(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
