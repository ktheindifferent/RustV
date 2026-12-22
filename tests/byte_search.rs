// SPDX-License-Identifier: GPL-3.0-only
//! Independent byte and window oracles for the generated scanner.
use std::{cell::Cell, sync::Arc};

mod host {
    pub fn rv_length(data: super::Arc<[u8]>) -> u64 {
        data.len() as u64
    }

    pub fn rv_check_width(width: u64) {
        assert_ne!(width, 0);
    }
}

include!(concat!(env!("RUSTV_CORE_DIR"), "/bytes.rs"));

fn compare(input: &[u8], delimiter: &[u8]) {
    let (front, back) = if delimiter.is_empty() {
        (Some(0), Some(input.len()))
    } else {
        let mut spans = input.windows(delimiter.len());
        (
            spans.clone().position(|w| w == delimiter),
            spans.rposition(|w| w == delimiter),
        )
    };
    let data: Arc<[u8]> = input.into();
    let part: Arc<[u8]> = delimiter.into();
    let left = rustv::rv_find(data.clone(), part.clone());
    let right = rustv::rv_rfind(data, part);
    assert_eq!(left, front.map(|i| i as u64), "{input:?} {delimiter:?}");
    assert_eq!(right, back.map(|i| i as u64), "{input:?} {delimiter:?}");
}

#[test]
fn all_short_pairs() {
    // 0 and 64 deliberately collide in the skip mask.
    let strings: Vec<Vec<u8>> = (1u32..1024)
        .map(|n| (0..n.ilog2()).map(|i| ((n >> i) & 1) as u8 * 64).collect())
        .collect();
    for data in &strings {
        for pattern in &strings[..256] {
            compare(data, pattern);
        }
    }
}

#[test]
fn word_boundaries() {
    for byte in 0..=255u8 {
        let mut data = [byte.wrapping_add(1); 72];
        for pos in 0..data.len() {
            data[pos] = byte;
            let buf = Arc::<[u8]>::from(&data[..]);
            let offset = Some(pos as u64);
            assert_eq!(rustv::rv_find_byte(buf.clone(), 0, byte.into()), offset);
            assert_eq!(
                rustv::rv_find_not(buf.clone(), 0, byte.wrapping_add(1).into()),
                offset
            );
            assert_eq!(rustv::rv_find_byte(buf, pos as u64 + 1, byte.into()), None);
            compare(&data, &[byte]);
            compare(&data, &data[pos..(pos + 9).min(data.len())]);
            data[pos] = byte.wrapping_add(1);
        }
    }
}

#[test]
fn long_periodic_and_missing_patterns() {
    for period in [1, 2, 3, 13, 32, 53, 129] {
        let input: Vec<_> = (0..2055).map(|i| (i % period) as u8).collect();
        for width in [2, 7, 8, 9, 15, 16, 31, 32, 33, 127, 513, 1024] {
            let mut pattern = input[517..][..width].to_vec();
            compare(&input, &pattern);
            pattern[width / 2] ^= 1;
            compare(&input, &pattern);
        }
    }
}

#[test]
fn repetitive_input_has_linear_work() {
    let width = 32768;
    let size = 131072;
    let reads = Cell::new(0);
    for mismatch in [0, 1, width / 2, width - 2, width - 1] {
        reads.set(0);
        let part = |i| {
            reads.set(reads.get() + 1);
            u64::from(i == mismatch)
        };
        let data = |_| {
            reads.set(reads.get() + 1);
            0
        };
        let plan = rustv::rv__prepare(width, part);
        assert_eq!(rustv::rv__scan(plan, size, data, data, part), None);
        assert!(reads.get() < 20 * (size + width), "{} reads", reads.get());
    }
}
