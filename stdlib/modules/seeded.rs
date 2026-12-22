// SPDX-License-Identifier: GPL-3.0-only
//! The playground calls the scalar functions directly. Native and
//! compiled web programs also have a shared-list API for user types.
mod arithmetic {
    include!(concat!(env!("RUSTV_CORE_DIR"), "/seeded.rs"));
}
pub(crate) use arithmetic::rustv as draws;

#[allow(
    non_camel_case_types,
    non_snake_case,
    unused_imports,
    unused_parens,
    unused_braces
)]
mod choices {
    use crate as rustv_modules;
    #[cfg(target_family = "wasm")]
    use crate::*;
    #[cfg(not(target_family = "wasm"))]
    use rustv_std::prelude::*;

    mod host {
        use rustv_std::RvList;

        pub(super) async fn rv__order(size: u64, count: u64, seed: u64) -> RvList<u64> {
            RvList::from_vec(super::super::draws::rv__order(size, count, seed).into_vec())
        }
    }

    include!(concat!(env!("RUSTV_CORE_DIR"), "/random.rs"));
}

#[allow(unused_imports)] // The playground shuffles its own values by the indices above.
pub use choices::{rv_pick, rv_sample, rv_shuffled, rv_weighted_index};

pub async fn rv_int_at(seed: u64, index: u64) -> u64 {
    draws::rv_int_at(seed, index)
}

pub async fn rv_unit_at(seed: u64, index: u64) -> f32 {
    draws::rv_unit_at(seed, index)
}

pub async fn rv_below_at(seed: u64, index: u64, limit: u64) -> Option<u64> {
    draws::rv_below_at(seed, index, limit)
}

pub async fn rv_noise(seed: u64, x: f32, y: f32) -> f32 {
    draws::rv_noise(seed, x, y)
}

pub async fn rv_tile_noise(
    seed: u64,
    x: f32,
    y: f32,
    columns: u64,
    rows: u64,
) -> Result<f32, String> {
    draws::rv_tile_noise(seed, x, y, columns, rows)
}

pub async fn rv_fractal_noise(seed: u64, x: f32, y: f32, layers: u64) -> Result<f32, String> {
    draws::rv_fractal_noise(seed, x, y, layers)
}
