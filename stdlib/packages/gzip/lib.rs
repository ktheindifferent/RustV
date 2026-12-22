// SPDX-License-Identifier: GPL-3.0-only
#![forbid(unsafe_code)]
//! Gzip byte buffers on the SDK's blocking pool.

#[path = "../../compression.rs"]
mod compression;
use compression::{decode, encode};
use rustv_std::{prelude::TaskFuture, worker};
use std::sync::Arc;

pub fn compress(data: Arc<[u8]>, level: u64) -> TaskFuture<Result<Arc<[u8]>, String>> {
    Box::pin(worker(move || encode(&data, level).map(Arc::from)))
}

pub fn decompress(data: Arc<[u8]>, limit: u64) -> TaskFuture<Result<Arc<[u8]>, String>> {
    Box::pin(worker(move || decode(&data, limit).map(Arc::from)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_header_and_binary_round_trip() {
        let input: Vec<_> = (0..=255u8).cycle().take(256 * 1024).collect();
        for level in [0, 1, 6, 9] {
            let data = encode(&input, level).unwrap();
            assert_eq!(data[..8], [31, 139, 8, 0, 0, 0, 0, 0]);
            assert_eq!(data, encode(&input, level).unwrap());
            assert_eq!(&*decode(&data, input.len() as u64).unwrap(), input);
            assert!(decode(&data, input.len() as u64 - 1).is_err());
        }
        assert!(encode(&[], 10).is_err());
        assert!(encode(&[], u64::MAX).is_err());
    }

    #[test]
    fn shared_limit_for_members() {
        let a = encode(b"one", 6).unwrap();
        let b = encode(b"two", 6).unwrap();
        let empty = encode(b"", 6).unwrap();
        assert!(decode(&empty, 0).unwrap().is_empty());
        assert!(decode(&a, 0).is_err());
        let members = [&*a, &*empty, &*b].concat();
        assert_eq!(&*decode(&members, 6).unwrap(), b"onetwo");
        assert!(decode(&members, 5).is_err());
    }

    #[test]
    fn check_trailer_even_at_exact_limit() {
        let mut data = encode(b"abc", 6).unwrap().to_vec();
        for len in 0..data.len() {
            assert!(decode(&data[..len], 3).is_err(), "accepted prefix {len}");
        }
        let crc = data.len() - 8;
        data[crc] ^= 1;
        assert!(decode(&data, 3).is_err());
        data[crc] ^= 1;
        data.push(1);
        assert!(decode(&data, 3).is_err());
    }
}
