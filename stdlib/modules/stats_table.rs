// SPDX-License-Identifier: GPL-3.0-only
//! Mergeable column summaries for binary records. Only opt-in median and
//! frequency tracking retain measurements, or one entry per distinct field.
use super::series::median;
use crate::csv_format::Rows;
use crate::native_core::rustv::{self as moments, rv_Extent as Extent, rv_Moments as Moments};
use rustv_std::{prelude::TaskFuture, worker, RvList};
use std::sync::{Arc, Mutex, OnceLock};
use tokio::sync::Semaphore;

impl Default for Moments {
    fn default() -> Self {
        moments::rv_empty_moments()
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    #[default]
    Empty,
    Integer,
    Float,
    Text,
    Bytes,
}

#[derive(Clone, Default)]
struct State {
    kind: Kind,
    missing: u64,
    size: Option<Extent<u64>>,
    strings: Option<Extent<Arc<[u8]>>>,
    integers: Option<Extent<i64>>,
    reals: Option<Extent<f64>>,
    total: i128,
    sum: Option<f64>,
    samples: Moments,
    values: Vec<f64>,
    counts: Option<Counts>,
}

#[derive(Clone)]
pub struct Column {
    pub p_kind: String,
    pub p_count: u64,
    pub p_missing: u64,
    pub p_min_length: Option<u64>,
    pub p_max_length: Option<u64>,
    pub p_minimum: Option<Arc<[u8]>>,
    pub p_maximum: Option<Arc<[u8]>>,
    pub p_sum: Option<String>,
    pub p_mean: Option<f64>,
    pub p_variance: Option<f64>,
    pub p_stddev: Option<f64>,
    pub p_median: Option<f64>,
    pub p_mode: Option<Arc<[u8]>>,
    pub p_distinct: Option<u64>,
}

impl State {
    fn add(&mut self, mut field: Arc<[u8]>, spec: Options) {
        if spec.p_trim {
            if let Ok(s) = std::str::from_utf8(&field) {
                if s.trim().len() != s.len() {
                    field = Arc::from(s.trim().as_bytes());
                }
            }
        }
        if spec.p_counts && (!spec.p_skip_empty || !field.is_empty()) {
            let counts = self.counts.take().unwrap_or_else(Counts::new);
            self.counts = Some(rustv::rv__record(counts, field.clone()));
        }
        if !spec.p_summarize {
            return;
        }
        self.size = moments::rv_include(self.size.take(), field.len() as u64);
        if field.is_empty() {
            self.missing += 1;
            if spec.p_zeros {
                self.samples = moments::rv_sample(self.samples, 0.0);
            }
            return;
        }
        self.strings = moments::rv_include(self.strings.take(), field.clone());
        let Ok(s) = std::str::from_utf8(&field) else {
            self.kind = Kind::Bytes;
            return;
        };
        if self.kind >= Kind::Text {
            return;
        }
        let x = if let Ok(i) = s.parse::<i64>() {
            self.kind = self.kind.max(Kind::Integer);
            self.integers = moments::rv_include(self.integers.take(), i);
            if let Some(sum) = self.sum.as_mut() {
                *sum += i as f64;
            } else {
                // Any u64 count of i64 observations fits an i128 sum.
                self.total += i as i128;
            }
            i as f64
        } else if let Some(x) = s.parse::<f64>().ok().filter(|x| x.is_finite()) {
            self.kind = Kind::Float;
            *self.sum.get_or_insert(self.total as f64) += x;
            x
        } else {
            self.kind = Kind::Text;
            return;
        };
        self.samples = moments::rv_sample(self.samples, x);
        self.reals = moments::rv_include_real(self.reals.take(), x);
        if spec.p_median {
            self.values.push(x);
        }
    }

    fn combine(&mut self, mut other: State) {
        self.kind = self.kind.max(other.kind);
        self.missing += other.missing;
        self.size = moments::rv_merge_extent(self.size.take(), other.size);
        self.strings = moments::rv_merge_extent(self.strings.take(), other.strings);
        self.integers = moments::rv_merge_extent(self.integers.take(), other.integers);
        self.reals = moments::rv_merge_real(self.reals.take(), other.reals);
        if self.sum.is_some() || other.sum.is_some() {
            self.sum = Some(
                self.sum.unwrap_or(self.total as f64) + other.sum.unwrap_or(other.total as f64),
            );
        } else {
            self.total += other.total;
        }
        self.samples = moments::rv_combine(self.samples, other.samples);
        self.values.append(&mut other.values);
        if let Some(more) = other.counts {
            self.counts = Some(match self.counts.take() {
                None => more,
                Some(counts) => rustv::rv__merge_counts(counts, more),
            });
        }
    }

    fn summary(self, spec: Options) -> Result<Column, String> {
        let numeric = matches!(self.kind, Kind::Float | Kind::Integer);
        if numeric
            && (!self.samples.p_mean.is_finite()
                || !self.samples.p_variance.is_finite()
                || self.sum.is_some_and(|x| !x.is_finite()))
        {
            return Err("statistical overflow".into());
        }
        fn format<T: ToString>(x: &T) -> Arc<[u8]> {
            x.to_string().into_bytes().into()
        }
        let (kind, min, max, sum) = match self.kind {
            Kind::Empty => ("empty", None, None, None),
            Kind::Integer => (
                "integer",
                self.integers.as_ref().map(|v| format(&v.p_low)),
                self.integers.as_ref().map(|v| format(&v.p_high)),
                Some(self.total.to_string()),
            ),
            Kind::Float => (
                "float",
                self.reals.as_ref().map(|v| format(&v.p_low)),
                self.reals.as_ref().map(|v| format(&v.p_high)),
                self.sum.map(|v| v.to_string()),
            ),
            Kind::Text | Kind::Bytes => (
                if self.kind == Kind::Bytes {
                    "bytes"
                } else {
                    "text"
                },
                self.strings.as_ref().map(|v| v.p_low.clone()),
                self.strings.as_ref().map(|v| v.p_high.clone()),
                None,
            ),
        };
        let distinct = spec
            .p_counts
            .then(|| self.counts.as_ref().map_or(0, |m| m.as_map().len() as u64));
        let mode = self.counts.and_then(rustv::rv__mode);
        Ok(Column {
            p_kind: kind.into(),
            p_count: self.size.as_ref().map_or(0, |v| v.p_count),
            p_missing: self.missing,
            p_min_length: self.size.as_ref().map(|v| v.p_low),
            p_max_length: self.size.as_ref().map(|v| v.p_high),
            p_minimum: min,
            p_maximum: max,
            p_sum: sum,
            p_mean: numeric.then_some(self.samples.p_mean),
            p_variance: numeric.then_some(self.samples.p_variance),
            p_stddev: numeric.then(|| moments::rv_deviation(self.samples)),
            p_median: if numeric && spec.p_median {
                Some(median(self.values)?)
            } else {
                None
            },
            p_mode: mode,
            p_distinct: distinct,
        })
    }
}

#[derive(Clone)]
pub(crate) struct Data {
    rows: u64,
    cells: Vec<State>,
}

include!(concat!(env!("RUSTV_CORE_DIR"), "/stats_columns.rs"));
pub use self::rustv::{rv_Frequency as Frequency, rv_Table as Table};
use self::rustv::{rv__Counts as Counts, rv__Options as Options};

pub async fn rv_table(
    columns: RvList<u64>,
    zeros: bool,
    median: bool,
    counts: bool,
) -> Result<Table, String> {
    rustv::rv_table(
        moments::RvList::from_shared(columns.into_shared()),
        zeros,
        median,
        counts,
    )
}

pub async fn rv_histograms(
    columns: RvList<u64>,
    trim: bool,
    skip_empty: bool,
) -> Result<Table, String> {
    rustv::rv_histograms(
        moments::RvList::from_shared(columns.into_shared()),
        trim,
        skip_empty,
    )
}

pub fn rv_accumulate(table: Table, rows: Rows) -> TaskFuture<Result<(), String>> {
    Box::pin(worker(move || rustv::rv_accumulate(table, rows)))
}

pub fn rv_merge(tables: RvList<Table>) -> TaskFuture<Result<Table, String>> {
    Box::pin(worker(move || {
        rustv::rv_merge(moments::RvList::from_shared(tables.into_shared()))
    }))
}

pub fn rv_ranked(
    table: Table,
    slot: u64,
    ascending: bool,
    limit: u64,
) -> TaskFuture<Result<RvList<Frequency>, String>> {
    Box::pin(worker(move || {
        rustv::rv_ranked(table, slot, ascending, limit)
            .map(|items| RvList::from_shared(items.into_shared()))
    }))
}

// The synchronous table operations already run on a worker. The async
// scheduler below also uses this lock to acquire its private snapshot.
mod host {
    use super::*;
    pub(crate) use crate::csv_format::Rows;
    pub(crate) use crate::task::worker_limit as rv_worker_limit;
    pub(crate) type Handle = Arc<Mutex<Data>>;

    pub(super) fn rv_allocate(length: u64) -> Handle {
        Arc::new(Mutex::new(Data {
            rows: 0,
            cells: vec![State::default(); length as usize],
        }))
    }

    fn snapshot(handle: &Handle) -> Result<Data, String> {
        Ok(handle.lock().map_err(|e| e.to_string())?.clone())
    }

    pub(super) fn rv_snapshot_data(handle: Handle) -> Result<Handle, String> {
        snapshot(&handle).map(|data| Arc::new(Mutex::new(data)))
    }

    pub(super) fn rv_narrowest(rows: Rows) -> Option<u64> {
        rows.as_slice().iter().map(|row| row.len() as u64).min()
    }

    pub(super) fn rv_update_cells(table: Table, rows: Rows) -> Result<(), String> {
        let mut data = table.p_data.lock().map_err(|e| e.to_string())?;
        data.rows = rustv::rv__row_total(data.rows, rows.len() as u64)?;
        for row in rows.as_slice() {
            for (&column, cell) in table.p_columns.as_slice().iter().zip(&mut data.cells) {
                cell.add(row.element(column), table.p_options);
            }
        }
        Ok(())
    }

    pub(super) fn rv_append_cells(copy: Handle, source: Handle) -> Result<(), String> {
        // Release the first lock before opening the destination.
        let other = snapshot(&source)?;
        let mut data = copy.lock().map_err(|e| e.to_string())?;
        data.rows = rustv::rv__row_total(data.rows, other.rows)?;
        for (a, b) in data.cells.iter_mut().zip(other.cells) {
            a.combine(b);
        }
        Ok(())
    }

    pub(super) fn rv_frequencies(handle: Handle, slot: u64) -> Result<Counts, String> {
        let data = handle.lock().map_err(|e| e.to_string())?;
        let cell = data
            .cells
            .get(usize::try_from(slot).map_err(|_| "invalid column slot")?)
            .ok_or("invalid column slot")?;
        Ok(cell.counts.clone().unwrap_or_else(Counts::new))
    }

    pub(super) async fn rv_snapshot(mut table: Table) -> Result<(Table, u64, u64), String> {
        if !table.p_options.p_summarize {
            return Err("histograms do not track numeric summaries".into());
        }
        worker(move || {
            let data = snapshot(&table.p_data)?;
            let rows = data.rows;
            let count = data.cells.len() as u64;
            table.p_data = Arc::new(Mutex::new(data));
            Ok((table, rows, count))
        })
        .await
    }

    fn summarize(table: Table, start: u64, count: u64) -> Result<RvList<Column>, String> {
        let cells = {
            let mut data = table.p_data.lock().map_err(|e| e.to_string())?;
            if start == 0 && count == data.cells.len() as u64 {
                std::mem::take(&mut data.cells)
            } else {
                let cell = data
                    .cells
                    .get_mut(start as usize)
                    .ok_or("invalid statistics column")?;
                vec![std::mem::take(cell)]
            }
        };
        cells
            .into_iter()
            .map(|cell| cell.summary(table.p_options))
            .collect::<Result<Vec<_>, _>>()
            .map(RvList::new)
    }

    pub(super) async fn rv_summarize(
        table: Table,
        start: u64,
        count: u64,
        workers: u64,
    ) -> Result<RvList<Column>, String> {
        // The RustV scheduler limits each batch. Share blocking capacity
        // across simultaneous descriptions and hold the permit through
        // the actual computation even when a waiting caller is cancelled.
        static SLOTS: OnceLock<Semaphore> = OnceLock::new();
        let permit = if workers == 1 {
            None
        } else {
            let slots = SLOTS.get_or_init(|| Semaphore::new(workers as usize));
            Some(slots.acquire().await.map_err(|e| e.to_string())?)
        };
        worker(move || {
            let _slot = permit;
            summarize(table, start, count)
        })
        .await
    }
}

mod schedule {
    #![allow(unused_braces, unused_parens, non_snake_case)]
    use super::host;
    use crate as rustv_modules;
    use rustv_std::prelude::*;
    include!(concat!(env!("RUSTV_CORE_DIR"), "/stats_table.rs"));
}
pub use schedule::rv_describe;
