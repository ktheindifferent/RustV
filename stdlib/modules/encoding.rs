// SPDX-License-Identifier: GPL-3.0-only
//! Text and binary encodings shared with standalone web games.
use rustv_std::RvList;
#[cfg(not(target_family = "wasm"))]
use rustv_std::prelude::TaskFuture;
use std::sync::Arc;

pub async fn rv_bytes(text: String) -> Arc<[u8]> {
    Arc::from(text.into_bytes())
}
pub async fn rv_text(bytes: Arc<[u8]>) -> Result<String, String> {
    String::from_utf8(bytes.to_vec()).map_err(|e| e.to_string())
}
/// Decode complete code units in the specified byte order. A BOM is data.
pub async fn rv_decode_utf16(data: Arc<[u8]>, little: bool, limit: u64) -> Option<String> {
    let (pairs, remainder) = data.as_chunks::<2>();
    if !remainder.is_empty() {
        return None;
    }
    let units = pairs.iter().map(|&pair| {
        if little { u16::from_le_bytes(pair) } else { u16::from_be_bytes(pair) }
    });
    let mut text = String::new();
    for scalar in char::decode_utf16(units) {
        let ch = scalar.ok()?;
        if ch.len_utf8() as u64 > limit - text.len() as u64 {
            return None;
        }
        text.push(ch);
    }
    Some(text)
}
// Scalar helpers called only within this module can leave unused async adapters.
#[allow(dead_code, unused_parens, unused_braces, non_camel_case_types, non_snake_case)]
mod conversions {
    use crate as rustv_modules;
    use rustv_std::prelude::*;
    include!(concat!(env!("RUSTV_CORE_DIR"), "/encoding.rs"));
}
pub use conversions::{rv_base64, rv_decode64, rv_hex, rv_hex_int, rv_hex_upper, rv_unhex};

/// Open an AES-GCM message whose 16-byte authentication tag follows its ciphertext.
#[cfg(not(target_family = "wasm"))]
pub fn rv_open_aes256_gcm(
    key: Arc<[u8]>,
    nonce: Arc<[u8]>,
    sealed: Arc<[u8]>,
    associated: Arc<[u8]>,
) -> TaskFuture<Result<Arc<[u8]>, String>> {
    Box::pin(super::crypto::rv_open(key, nonce, sealed, associated))
}

// The synchronous module reads borrowed file chunks with no asynchronous
// callback per byte. Native files and in-memory programs share all rounds.
pub(crate) mod digests {
    include!(concat!(env!("RUSTV_CORE_DIR"), "/digests.rs"));
}
use digests::rustv as hashes;
#[cfg(not(target_family = "wasm"))]
#[path = "digest_stream.rs"]
mod stream;
#[cfg(not(target_family = "wasm"))]
pub use stream::Sha1;

pub async fn rv_sha1(bytes: Arc<[u8]>) -> String {
    hashes::rv_sha1(bytes)
}
pub async fn rv_sha1_parts(parts: RvList<Arc<[u8]>>) -> String {
    hashes::rv_sha1_parts(hashes::RvList::new(parts.into_vec()))
}
pub async fn rv_sha1_bucket(value: String, dimensions: u64) -> u64 {
    hashes::rv_sha1_bucket(value, dimensions)
}

pub async fn rv_u64_le(value: u64) -> Arc<[u8]> {
    Arc::from(value.to_le_bytes())
}

// Binary formats often use nonstandard widths, e.g. a 24-bit color.
// Require a lossless encoding even at the edges of the int range.
fn uint(value: u64, width: u64, little: bool) -> Result<Arc<[u8]>, String> {
    if !(1..=8).contains(&width) {
        return Err("integer width must be 1 to 8 bytes".into());
    }
    if width < 8 && value >> (width * 8) != 0 {
        return Err("integer does not fit the requested width".into());
    }
    let n = width as usize;
    Ok(if little {
        Arc::from(&value.to_le_bytes()[..n])
    } else {
        Arc::from(&value.to_be_bytes()[8 - n..])
    })
}

pub async fn rv_uint_le(value: u64, width: u64) -> Result<Arc<[u8]>, String> {
    uint(value, width, true)
}

pub async fn rv_uint_be(value: u64, width: u64) -> Result<Arc<[u8]>, String> {
    uint(value, width, false)
}

fn read_uint(data: &[u8], offset: u64, width: u64, little: bool) -> Option<u64> {
    if !(1..=8).contains(&width) {
        return None;
    }
    let n = width as usize;
    // Do not add an untrusted offset to the width or truncate it on wasm32.
    let field = data.get(usize::try_from(offset).ok()?..)?.get(..n)?;
    let mut padded = [0; 8];
    Some(if little {
        padded[..n].copy_from_slice(field);
        u64::from_le_bytes(padded)
    } else {
        padded[8 - n..].copy_from_slice(field);
        u64::from_be_bytes(padded)
    })
}

pub async fn rv_read_uint_le(data: Arc<[u8]>, offset: u64, width: u64) -> Option<u64> {
    read_uint(&data, offset, width, true)
}

pub async fn rv_read_uint_be(data: Arc<[u8]>, offset: u64, width: u64) -> Option<u64> {
    read_uint(&data, offset, width, false)
}

pub async fn rv_sha256(bytes: Arc<[u8]>) -> String {
    use sha2::Digest;
    format!("{:x}", sha2::Sha256::digest(bytes))
}
pub async fn rv_sha256_parts(parts: RvList<Arc<[u8]>>) -> String {
    use sha2::{Digest, Sha256};
    let mut digest = Sha256::new();
    for part in parts.elements() {
        digest.update(part);
    }
    format!("{:x}", digest.finalize())
}
