// SPDX-License-Identifier: GPL-3.0-only
#![forbid(unsafe_code)]

#[path = "../stdlib/zstandard.rs"]
mod zstandard;
use std::io::{self, Read, Write};
use zstandard::{Decoder, Encoder};

fn encode(bytes: &[u8], level: u64, chunk: usize) -> Vec<u8> {
    let mut encoder = Encoder::new(Vec::new(), level).unwrap();
    for part in bytes.chunks(chunk) {
        encoder.write_all(part).unwrap();
    }
    encoder.finish().unwrap()
}

fn decode(bytes: &[u8]) -> io::Result<Vec<u8>> {
    let mut decoder = Decoder::new(bytes, 27);
    let mut result = Vec::new();
    decoder.read_to_end(&mut result)?;
    Ok(result)
}

#[test]
fn block_sizes_and_flush() {
    for n in [0, 1, 2, 11, 32, 4095, 131071, 131072, 131073, 393216] {
        let bytes: Vec<u8> = (0..n).map(|i| (i % 251) as u8).collect();
        for level in [1, 3] {
            let data = encode(&bytes, level, 43);
            assert_eq!(data, encode(&bytes, level, 262144));
            assert_eq!(decode(&data).unwrap(), bytes);
            if n > 4096 {
                assert!(data.len() < n / 8);
            }
        }
    }
    let mut writer = Encoder::new(Vec::new(), 3).unwrap();
    for _ in 0..7 {
        writer.write_all(b"partial block").unwrap();
        writer.flush().unwrap();
    }
    assert_eq!(
        decode(&writer.finish().unwrap()).unwrap(),
        b"partial block".repeat(7)
    );
}

#[test]
fn blocks_and_frame_boundaries() {
    let raw = encode(b"abc", 3, 1);
    let repeated = encode(&[7; 64], 3, 1);
    let coded = encode(&b"data".repeat(500), 3, 1);
    assert_eq!((raw[6] >> 1) & 3, 0);
    assert_eq!((repeated[6] >> 1) & 3, 1);
    assert_eq!((coded[6] >> 1) & 3, 2);
    let skip = [0x5f, 0x2a, 0x4d, 0x18, 3, 0, 0, 0, 9, 8, 7];
    let frames = [&raw[..], &skip, &repeated, &coded, &skip].concat();
    let plain = [&b"abc"[..], &[7; 64], &b"data".repeat(500)].concat();
    assert_eq!(decode(&frames).unwrap(), plain);
    assert!(decode(&skip[..10]).is_err());
    assert!(decode(&frames[..frames.len() - 1]).is_err());
    for i in 0..coded.len() {
        assert!(decode(&coded[..i]).is_err(), "accepted {i}-byte prefix");
    }
}

#[test]
fn exact_literal_bit_count() {
    // A one-bit code for each of the two symbols, no sequences. Neither
    // padding below the codes nor a missing final symbol is permitted.
    let frame = [
        40, 181, 47, 253, 32, 16, 77, 0, 0, 2, 65, 1, 128, 16, 85, 85, 1, 0,
    ];
    assert_eq!(decode(&frame).unwrap(), [0, 1].repeat(8));
    let mut extra = frame;
    extra[16] = 2;
    assert!(decode(&extra).is_err());
    let mut short = frame;
    short[5] = 17;
    short[9] = 18;
    assert!(decode(&short).is_err());
}

#[test]
fn frame_checks() {
    // Empty single-segment frame with the low 32 bits of XXH64("").
    let empty = [40, 181, 47, 253, 36, 0, 1, 0, 0, 153, 233, 216, 81];
    assert!(decode(&empty).unwrap().is_empty());
    for at in [0, 5, 9, 10, 11, 12] {
        let mut bad = empty;
        bad[at] ^= 1;
        assert!(decode(&bad).is_err());
    }
    let invalid = [
        &[8, 0, 1, 0, 0][..],            // reserved bit
        &[33, 1, 0, 1, 0, 0],            // external dictionary
        &[0, 137, 1, 0, 0],              // window over 128 MiB
        &[32, 0, 7, 0, 0],               // reserved block type
        &[32, 2, 9, 0, 0, b'X'],         // wrong frame size
        &[32, 0, 9, 0, 0, b'X'],         // block larger than window
        &[0, 0, 21, 0, 0, 0, 1],         // missing sequence header
        &[0, 0, 37, 0, 0, 0, 1, 252, 1], // repeat without tables
    ];
    for payload in invalid {
        let data = [&empty[..4], payload].concat();
        assert!(decode(&data).is_err(), "accepted {payload:?}");
    }
}

struct Short<T>(T, bool);
impl<T: Read> Read for Short<T> {
    fn read(&mut self, dest: &mut [u8]) -> io::Result<usize> {
        self.1 = !self.1;
        if self.1 {
            return Err(io::ErrorKind::Interrupted.into());
        }
        let n = dest.len().min(3);
        self.0.read(&mut dest[..n])
    }
}

impl<T: Write> Write for Short<T> {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        self.0.write(&data[..data.len().min(2)])
    }

    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}

#[test]
fn short_transfers() {
    let mut writer = Encoder::new(Short(Vec::new(), false), 1).unwrap();
    let bytes = b"interruptible".repeat(14000);
    writer.write_all(&bytes).unwrap();
    let compressed = writer.finish().unwrap().0;
    let mut decoder = Decoder::new(Short(compressed.as_slice(), false), 27);
    assert_eq!(decoder.read(&mut []).unwrap(), 0);
    let mut plain = Vec::new();
    decoder.read_to_end(&mut plain).unwrap();
    assert_eq!(plain, bytes);
    assert_eq!(decoder.read(&mut [0]).unwrap(), 0);
    let mut small = [0; 12];
    let mut limited = Encoder::new(&mut small[..], 3).unwrap();
    limited.write_all(b"refuse partial").unwrap();
    assert!(limited.finish().is_err());
}

// Use the system command only for the independent interoperability run.
// The RustV codec itself needs neither that command nor a native library.
#[test]
#[ignore]
fn reference_frames() {
    let plain = std::fs::read("plain").unwrap();
    for level in [1, 3] {
        let data = encode(&plain, level, 113);
        assert_eq!(decode(&data).unwrap(), plain);
        std::fs::write(format!("written-{level}"), data).unwrap();
    }
    for level in [1, 5, 12, 19] {
        let mut data = std::fs::read(format!("input-{level}")).unwrap();
        assert_eq!(decode(&data).unwrap(), plain);
        *data.last_mut().unwrap() ^= 1;
        assert!(decode(&data).is_err());
    }
}
