// SPDX-License-Identifier: GPL-3.0-only
//! Adapt the synchronous statistics implementation to the SDK list type.
use rustv_std::RvList;

mod implementation {
    use self::rustv::{rv_Series, rv_Summary, rv_series};
    include!("../types/stats_types.rs");
    include!(concat!(env!("RUSTV_CORE_DIR"), "/stats_series.rs"));
}

use implementation::rustv;
pub use implementation::{Series, Summary};

pub async fn rv_series() -> Series {
    rustv::rv_series()
}

pub async fn rv_add(series: Series, value: f64) -> Result<Series, String> {
    rustv::rv_add(series, value)
}

pub async fn rv_combine(first: Series, second: Series) -> Result<Series, String> {
    rustv::rv_combine(first, second)
}

pub async fn rv_summary(series: Series) -> Option<Summary> {
    rustv::rv_summary(series)
}

pub async fn rv_summarize(values: RvList<f64>) -> Result<Summary, String> {
    rustv::rv_summarize(rustv::RvList::from_shared(values.into_shared()))
}

pub async fn rv_median(values: RvList<f64>) -> Result<f64, String> {
    rustv::rv_median(rustv::RvList::from_shared(values.into_shared()))
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn median(values: std::sync::Arc<Vec<f64>>) -> Result<f64, String> {
    rustv::rv_median(rustv::RvList::from_shared(values))
}

pub async fn rv_moving_summary(values: RvList<f64>, width: u64) -> Result<RvList<Summary>, String> {
    rustv::rv_moving_summary(rustv::RvList::from_shared(values.into_shared()), width)
        .map(|items| RvList::from_shared(items.into_shared()))
}

pub async fn rv_moving_variance(values: RvList<f64>, width: u64) -> Result<RvList<f64>, String> {
    rustv::rv_moving_variance(rustv::RvList::from_shared(values.into_shared()), width)
        .map(|items| RvList::from_shared(items.into_shared()))
}

pub async fn rv_moving_stddev(values: RvList<f64>, width: u64) -> Result<RvList<f64>, String> {
    rustv::rv_moving_stddev(rustv::RvList::from_shared(values.into_shared()), width)
        .map(|items| RvList::from_shared(items.into_shared()))
}
