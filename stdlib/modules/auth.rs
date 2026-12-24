// SPDX-License-Identifier: GPL-3.0-only
//! Share the RustV implementation with native workers and web programs.
use crate::encoding::digests::rustv;
use std::sync::Arc;

#[cfg(not(target_family = "wasm"))]
use rustv_std::worker;

#[cfg(target_family = "wasm")]
async fn worker<T>(run: impl FnOnce() -> T) -> T {
    run()
}

pub async fn rv_hmac_sha256(key: Arc<[u8]>, data: Arc<[u8]>) -> Arc<[u8]> {
    worker(move || rustv::rv_hmac_sha256(key, data)).await
}

pub async fn rv_verify_hmac_sha256(key: Arc<[u8]>, data: Arc<[u8]>, tag: Arc<[u8]>) -> bool {
    worker(move || {
        rustv::rv_verify_hmac_sha256(key, data, tag, |x, y| {
            constant_time_eq::constant_time_eq(&x, &y)
        })
    })
    .await
}

pub async fn rv_hkdf_sha256(
    secret: Arc<[u8]>,
    salt: Arc<[u8]>,
    context: Arc<[u8]>,
    count: u64,
) -> Result<Arc<[u8]>, String> {
    worker(move || rustv::rv_hkdf_sha256(secret, salt, context, count)).await
}
