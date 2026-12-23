// SPDX-License-Identifier: GPL-3.0-only
//! Raw page calls used by Parquet. The SDK supplies the workspace and
//! output slices, and the RustV codec parses and emits every tag.
#![forbid(unsafe_code)]

include!(concat!(env!("RUSTV_CORE_DIR"), "/snappy.rs"));

#[derive(Debug)]
pub struct Error(&'static str);

impl std::fmt::Display for Error {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(self.0)
    }
}

impl std::error::Error for Error {}

pub mod raw {
    use super::{rustv, Error};

    pub fn max_compress_len(size: usize) -> usize {
        usize::try_from(rustv::rv_snappy_bound(size as u64)).unwrap_or(0)
    }

    pub fn decompress_len(data: &[u8]) -> Result<usize, Error> {
        let result = rustv::rv_snappy_size(data);
        if !result.p_valid {
            return Err(Error("invalid Snappy page length"));
        }
        usize::try_from(result.p_size).map_err(|_| Error("Snappy page too large"))
    }

    pub struct Encoder(Vec<u8>);

    impl Encoder {
        pub fn new() -> Self {
            Self(vec![0; rustv::rv_snappy_space() as usize])
        }

        pub fn compress(&mut self, data: &[u8], output: &mut [u8]) -> Result<usize, Error> {
            let n = rustv::rv_snappy_pack(data, output, &mut self.0);
            if n == 0 {
                return Err(Error("invalid Snappy page size or short output"));
            }
            Ok(n as usize)
        }
    }

    pub struct Decoder;

    impl Decoder {
        pub fn new() -> Self {
            Self
        }

        pub fn decompress(&mut self, data: &[u8], output: &mut [u8]) -> Result<usize, Error> {
            let n = rustv::rv_snappy_unpack(data, output);
            n.checked_sub(1)
                .map(|size| size as usize)
                .ok_or(Error("invalid Snappy block or short output"))
        }
    }
}
