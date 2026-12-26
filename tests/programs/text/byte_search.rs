// SPDX-License-Identifier: GPL-3.0-only
//! Independent byte and window oracles for the generated scanner.
use std::{cell::Cell, sync::Arc};

#[path = "../../../stdlib/modules/bytes/byte_storage.rs"]
mod host;

include!(concat!(env!("RUSTV_CORE_DIR"), "/bytes.rs"));

fn check_utf8(input: &[u8]) {
    let data: Arc<[u8]> = input.into();
    if let Ok(text) = std::str::from_utf8(input) {
        assert_eq!(&*rustv::rv_bytes(text.to_owned()), input);
    }
    let expected = std::str::from_utf8(input).map(str::to_owned).map_err(|error| error.to_string());
    assert_eq!(rustv::rv_text(data.clone()), expected, "{input:?}");
    assert_eq!(rustv::rv__utf8_text(data.clone(), 0, input.len() as u64), expected, "{input:?}");
    let valid = std::str::from_utf8(input).is_ok();
    let plain = valid && !input.iter().any(|b| matches!(b, 0..=8 | 14..=31 | 127));
    assert_eq!(rustv::rv_valid_utf8(data.clone()), valid, "{input:?}");
    assert_eq!(rustv::rv_plain_utf8(data.clone()), plain, "{input:?}");
    assert_eq!(rustv::rv_utf8_lossy(data), String::from_utf8_lossy(input), "{input:?}");
}

#[test]
fn utf8_boundaries_and_errors() {
    check_utf8(b"");
    for pair in 0..=u16::MAX {
        let bytes = pair.to_be_bytes();
        check_utf8(&bytes);
        for first in [0xe0, 0xed, 0xf0, 0xf4] {
            check_utf8(&[first, bytes[0], bytes[1], 0xbf, b'!']);
        }
    }
    for cp in (0..=0x10ffff).filter_map(char::from_u32) {
        check_utf8(cp.encode_utf8(&mut [0; 4]).as_bytes());
    }
}

#[test]
#[should_panic(expected = "byte range out of bounds")]
fn bad_inclusive_range() {
    rustv::rv_index_range(b"a".as_slice().into(), 0, None, true);
}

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

#[test]
fn segment_edges() {
    let alphabet = [b'\n', b'\r', 0xff];
    for n in 0..=6 {
        for mut pattern in 0..3u32.pow(n) {
            let input: Arc<[u8]> = (0..n).map(|_| {
                let value = alphabet[(pattern % 3) as usize];
                pattern /= 3;
                value
            }).collect();
            let lines: Vec<_> = input.split_inclusive(|&b| b == b'\n').collect();
            for (first, last) in [(1, 1), (1, 4), (2, 2), (2, 8), (4, 6)] {
                let expected = lines.iter().skip(first - 1).take(last - first + 1)
                    .map(|line| match line.strip_suffix(b"\n") {
                        Some(part) => part.strip_suffix(b"\r").unwrap_or(part),
                        None => *line,
                    }).collect::<Vec<_>>();
                let actual = rustv::rv_line_range(input.clone(), first as u64, last as u64);
                assert_eq!(actual.as_slice().iter().map(AsRef::as_ref).collect::<Vec<_>>(), expected);
            }
            let all = rustv::rv_first_lines(input.clone(), u64::MAX);
            assert_eq!(all.as_slice().iter().map(AsRef::as_ref).collect::<Vec<_>>(), lines);
            for width in 1..=7 {
                let chunks = rustv::rv_chunks(input.clone(), width);
                let exact = rustv::rv_chunks_exact(input.clone(), width);
                let windows = rustv::rv_windows(input.clone(), width);
                let read = |plan: rustv::rv_Chunks| {
                    let mut pos = 0;
                    std::iter::from_fn(move || {
                        let (part, next) = rustv::rv__next_chunk(plan.clone(), pos)?;
                        pos = next;
                        Some(part)
                    })
                };
                let taken: Vec<_> = read(chunks).collect();
                let full: Vec<_> = read(exact).collect();
                assert!(taken.iter().map(AsRef::as_ref).eq(input.chunks(width as usize)));
                assert!(full.iter().map(AsRef::as_ref).eq(input.chunks_exact(width as usize)));
                let mut pos = 0;
                for expected in input.windows(width as usize) {
                    let (part, next) = rustv::rv__next_window(windows.clone(), pos).unwrap();
                    assert_eq!(part.as_ref(), expected);
                    pos = next;
                }
                assert!(rustv::rv__next_window(windows, pos).is_none());
            }
        }
    }
}

#[test]
fn buffer_assembly() {
    let all: Vec<u64> = (0..=255).collect();
    let raw = rustv::rv_from_octets(rustv::RvList::new(all)).unwrap();
    assert!(raw.iter().copied().eq(0..=255));
    assert!(rustv::rv_from_octets(rustv::RvList::new(vec![255, 256])).is_none());
    for width in 1..=258 {
        let parts: Vec<Arc<[u8]>> = raw.chunks(width).map(Arc::from).collect();
        let expected = parts.join(b"\n\0".as_slice());
        let joined = rustv::rv_join(rustv::RvList::new(parts), b"\n\0".as_slice().into());
        assert_eq!(joined.as_ref(), expected);
    }
}
