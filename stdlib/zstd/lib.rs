// SPDX-License-Identifier: GPL-3.0-only
//! Internal adapter for the Parquet page codec and RustV streams.
//! The package name lets the workspace select this implementation without
//! editing Parquet. Only the calls needed by those consumers are supported.
#![forbid(unsafe_code)]

#[path = "../zstandard.rs"]
mod stream;

use stream::rustv;
pub use stream::{Decoder, Encoder};

pub mod zstd_safe {
    use super::rustv;

    pub fn compress_bound(size: usize) -> usize {
        rustv::rv_zstd_page_bound(size as u64) as usize
    }

    pub fn get_frame_content_size(data: &[u8]) -> Result<Option<u64>, std::io::Error> {
        let result = rustv::rv_zstd_content_size(data);
        if !result.p_valid {
            return Err(std::io::ErrorKind::InvalidData.into());
        }
        Ok(result.p_known.then_some(result.p_size))
    }
}

pub mod bulk {
    use super::{rustv, zstd_safe};
    use std::io::{self, Cursor};
    use std::marker::PhantomData;

    // Parquet reserves the page budget and appends at the current length.
    // Lend only that allocation. On error leave every previous page intact.
    fn append(
        dest: &mut Cursor<&mut Vec<u8>>,
        limit: usize,
        encode: impl FnOnce(&mut [u8]) -> Option<usize>,
    ) -> io::Result<usize> {
        let at = dest.get_ref().len();
        let available = dest.get_ref().capacity() - at;
        if dest.position() != at as u64 || limit > available {
            return Err(io::ErrorKind::WriteZero.into());
        }
        let buffer = dest.get_mut();
        buffer.resize(at + limit, 0);
        let Some(n) = encode(&mut buffer[at..]).filter(|n| *n <= limit) else {
            buffer.truncate(at);
            return Err(io::ErrorKind::InvalidData.into());
        };
        buffer.truncate(at + n);
        dest.set_position((at + n) as u64);
        Ok(n)
    }

    pub struct Compressor<'a> {
        work: Vec<u8>,
        level: u64,
        marker: PhantomData<&'a ()>,
    }

    impl Compressor<'static> {
        pub fn new(level: i32) -> io::Result<Self> {
            let mut work = vec![0; rustv::rv_zstd_encode_space() as usize];
            if !rustv::rv_zstd_encode_init(&mut work) {
                return Err(io::ErrorKind::InvalidInput.into());
            }
            Ok(Self {
                work,
                level: level.max(0) as u64,
                marker: PhantomData,
            })
        }

        pub fn compress_to_buffer(
            &mut self,
            input: &[u8],
            dest: &mut Cursor<&mut Vec<u8>>,
        ) -> io::Result<usize> {
            let bound = zstd_safe::compress_bound(input.len());
            append(dest, bound, |output| {
                let n = rustv::rv_zstd_pack_page(input, output, &mut self.work, self.level);
                (n != 0).then_some(n as usize)
            })
        }
    }

    pub struct Decompressor<'a> {
        work: Vec<u8>,
        block: Vec<u8>,
        marker: PhantomData<&'a ()>,
    }

    impl Decompressor<'static> {
        pub fn new() -> io::Result<Self> {
            Ok(Self {
                work: vec![0; rustv::rv_zstd_decode_space() as usize],
                block: vec![0; rustv::rv_zstd_block_size() as usize],
                marker: PhantomData,
            })
        }

        pub fn decompress_to_buffer(
            &mut self,
            input: &[u8],
            dest: &mut Cursor<&mut Vec<u8>>,
        ) -> io::Result<usize> {
            let available = dest.get_ref().capacity() - dest.get_ref().len();
            append(dest, available, |output| {
                let n = rustv::rv_zstd_unpack_page(input, output, &mut self.work, &mut self.block);
                (n as usize).checked_sub(1)
            })
        }
    }
}
