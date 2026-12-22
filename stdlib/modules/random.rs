// SPDX-License-Identifier: GPL-3.0-only
//! Shared cursors live on the host. RustV selects bounds, prepares the
//! seed and generates both indexed and sequential draws.
pub use super::random_stream::Generator;
pub use super::seeded::*;

#[allow(non_camel_case_types, non_snake_case, unused_parens, unused_braces)]
mod native {
    use crate as rustv_modules;
    use rustv_std::prelude::*;

    mod host {
        use crate::entropy;
        pub(super) use crate::random_stream::{rv_sample_stream, rv_start};
        use rustv_std::{worker, RvArray};
        use std::sync::Arc;

        pub(super) async fn rv_word() -> Result<RvArray<u8, 8>, String> {
            let mut word = [0; 8];
            entropy::fill(&mut word)
                .map_err(|error| format!("operating system random source failed: {error}"))?;
            Ok(RvArray(word))
        }

        // random.int has always been infallible at the language boundary.
        // A provider failure must never yield a predictable replacement.
        pub(super) async fn rv_required_word() -> RvArray<u8, 8> {
            rv_word().await.expect("random.int requires OS entropy")
        }

        pub(super) async fn rv_fill(size: u64) -> Result<Arc<[u8]>, String> {
            let count = usize::try_from(size).map_err(|_| "random byte count is too large")?;
            worker(move || {
                let mut bytes = Vec::new();
                bytes
                    .try_reserve_exact(count)
                    .map_err(|error| format!("could not allocate random bytes: {error}"))?;
                bytes.resize(count, 0);
                entropy::fill(&mut bytes)
                    .map_err(|error| format!("operating system random source failed: {error}"))?;
                Ok(Arc::from(bytes))
            })
            .await
        }
    }
    include!(concat!(env!("RUSTV_CORE_DIR"), "/random_native.rs"));
}
pub use native::{rv_below, rv_bytes, rv_hc128, rv_int, rv_int_between};
