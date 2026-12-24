// SPDX-License-Identifier: GPL-3.0-only
//! The synchronous RustV digest accepts borrowed byte reads from io::copy.
use super::hashes;
use std::io;

pub struct Sha1(hashes::rv__Sha1);

impl Default for Sha1 {
    fn default() -> Self {
        Self(hashes::rv__sha1_start())
    }
}

impl Sha1 {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update(&mut self, data: impl AsRef<[u8]>) {
        let chunk = data.as_ref();
        self.0 = hashes::rv__sha1_feed(self.0.clone(), chunk.len() as u64, |i| {
            chunk[i as usize].into()
        });
    }

    pub fn finish(self) -> String {
        hashes::rv__sha1_hex(self.0)
    }

    pub(crate) fn stamp(self) -> (String, u64) {
        hashes::rv__sha1_stamp(self.0)
    }
}

impl io::Write for Sha1 {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.update(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
