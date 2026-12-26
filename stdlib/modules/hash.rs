// SPDX-License-Identifier: GPL-3.0-only
//! Immutable snapshots share the RustV engine with the playground.
use std::sync::Arc;

#[allow(unused, nonstandard_style)]
#[forbid(unsafe_code)]
mod engine {
    include!(concat!(env!("RUSTV_CORE_DIR"), "/hash.rs"));
}

#[allow(non_snake_case)]
mod host {
    use super::engine::native::{Buffer, View};
    use std::sync::Arc;

    pub(super) fn rv__borrow<T>(data: Arc<[u8]>, read: impl Fn(View) -> T) -> T {
        read(View::Read(&data))
    }

    pub(super) fn rv__utf8(value: String) -> Arc<[u8]> {
        value.into_bytes().into()
    }

    pub(super) fn rv__bytes(size: u64, fill: impl Fn(Buffer)) -> Arc<[u8]> {
        let mut out = vec![0; size as usize];
        fill(Buffer::new(&mut out));
        out.into()
    }

    #[cfg(not(target_family = "wasm"))]
    include!(concat!(env!("RUSTV_CORE_DIR"), "/hash_compare.rs"));

    #[cfg(target_family = "wasm")]
    pub(crate) fn rv__secure_compare(first: Arc<[u8]>, second: Arc<[u8]>) -> bool {
        constant_time_eq::constant_time_eq(&first, &second)
    }
}

pub(crate) use host::rv__secure_compare;

pub async fn rv_adler32(data: Arc<[u8]>) -> u64 {
    engine::rv_adler32(data)
}

pub async fn rv_adler32_append(previous: u64, data: Arc<[u8]>) -> u64 {
    engine::rv_adler32_append(previous, data)
}

pub async fn rv_crc32(data: Arc<[u8]>) -> u64 {
    engine::rv_crc32(data)
}

pub async fn rv_crc32_append(previous: u64, data: Arc<[u8]>) -> u64 {
    engine::rv_crc32_append(previous, data)
}

#[derive(Clone)]
pub struct Blake3(Arc<engine::rv_Blake3>);

pub async fn rv_blake3() -> Blake3 {
    Blake3(Arc::new(engine::rv_blake3()))
}

pub async fn rv_keyed(key: Arc<[u8]>) -> Result<Blake3, String> {
    engine::rv_keyed(key).map(|value| Blake3(Arc::new(value)))
}

pub async fn rv_derive_key(context: String) -> Blake3 {
    Blake3(Arc::new(engine::rv_derive_key(context)))
}

pub async fn rv_update(state: Blake3, bytes: Arc<[u8]>) -> Blake3 {
    Blake3(Arc::new(engine::rv_update(
        Arc::unwrap_or_clone(state.0),
        bytes,
    )))
}

pub async fn rv_digest(state: Blake3) -> Arc<[u8]> {
    engine::rv_digest(Arc::unwrap_or_clone(state.0))
}

pub async fn rv_output(state: Blake3, offset: u64, length: u64) -> Result<Arc<[u8]>, String> {
    engine::rv_output(Arc::unwrap_or_clone(state.0), offset, length)
}

pub async fn rv_equal(first: Arc<[u8]>, second: Arc<[u8]>) -> bool {
    engine::rv_equal(first, second)
}

#[cfg(not(target_family = "wasm"))]
#[path = "hash/hash_files.rs"]
mod files;
#[cfg(not(target_family = "wasm"))]
pub use files::{rv_mapped, rv_pool, rv_read, Pool};
