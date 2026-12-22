// SPDX-License-Identifier: GPL-3.0-only
//! Mergeable column summaries for binary records. Only opt-in median and
//! frequency tracking retain measurements, or one entry per distinct field.
use super::series::median;
use crate::csv_format::Rows;
use crate::native_core::rustv::{self as moments, rv_Extent as Extent, rv_Moments as Moments};
use rustv_std::{prelude::TaskFuture, worker, RvList};
use std::collections::HashMap;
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

#[derive(Clone, Copy, PartialEq, Eq)]
struct Options {
    summarize: bool,
    zeros: bool,
    median: bool,
    counts: bool,
    trim: bool,
    skip_empty: bool,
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
    counts: HashMap<Arc<[u8]>, u64>,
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

#[derive(Clone)]
pub struct Frequency {
    pub p_value: Arc<[u8]>,
    pub p_count: u64,
}

impl State {
    fn add(&mut self, mut field: Arc<[u8]>, spec: Options) {
        if spec.trim {
            if let Ok(s) = std::str::from_utf8(&field) {
                if s.trim().len() != s.len() {
                    field = Arc::from(s.trim().as_bytes());
                }
            }
        }
        if spec.counts && (!spec.skip_empty || !field.is_empty()) {
            *self.counts.entry(field.clone()).or_default() += 1;
        }
        if !spec.summarize {
            return;
        }
        self.size = moments::rv_include(self.size.take(), field.len() as u64);
        if field.is_empty() {
            self.missing += 1;
            if spec.zeros {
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
        if spec.median {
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
        for (field, count) in other.counts {
            *self.counts.entry(field).or_default() += count;
        }
    }

    fn summary(mut self, spec: Options) -> Result<Column, String> {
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
        let mut mode = None;
        let mut top = 1;
        for (value, &count) in &self.counts {
            if count > top {
                mode = Some(value.clone());
                top = count;
            } else if count == top {
                mode = None;
            }
        }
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
            p_median: if numeric && spec.median {
                median(&mut self.values)
            } else {
                None
            },
            p_mode: mode,
            p_distinct: spec.counts.then_some(self.counts.len() as u64),
        })
    }
}

#[derive(Clone)]
struct Data {
    rows: u64,
    cells: Vec<State>,
}

#[derive(Clone)]
pub struct Table {
    columns: RvList<u64>,
    options: Options,
    data: Arc<Mutex<Data>>,
}

impl Table {
    fn new(columns: RvList<u64>, options: Options) -> Result<Self, String> {
        if columns.len() > 65536 {
            return Err("at most 65536 columns may be tracked".into());
        }
        let data = Data {
            rows: 0,
            cells: vec![State::default(); columns.len()],
        };
        Ok(Self {
            columns,
            options,
            data: Arc::new(Mutex::new(data)),
        })
    }

    fn snapshot(&self) -> Result<Data, String> {
        Ok(self.data.lock().map_err(|e| e.to_string())?.clone())
    }
}

pub async fn rv_table(
    columns: RvList<u64>,
    zeros: bool,
    median: bool,
    counts: bool,
) -> Result<Table, String> {
    Table::new(
        columns,
        Options {
            summarize: true,
            zeros,
            median,
            counts,
            trim: false,
            skip_empty: false,
        },
    )
}

pub async fn rv_histograms(
    columns: RvList<u64>,
    trim: bool,
    skip_empty: bool,
) -> Result<Table, String> {
    Table::new(
        columns,
        Options {
            summarize: false,
            zeros: false,
            median: false,
            counts: true,
            trim,
            skip_empty,
        },
    )
}

pub fn rv_accumulate(table: Table, rows: Rows) -> TaskFuture<Result<(), String>> {
    Box::pin(worker(move || {
        // Reject short rows before adding any samples from this batch.
        if let Some(max) = table.columns.elements().max() {
            if rows.elements().any(|row| max >= row.len() as u64) {
                return Err(format!("missing column {max} in statistics batch"));
            }
        }
        let mut data = table.data.lock().map_err(|e| e.to_string())?;
        data.rows = data
            .rows
            .checked_add(rows.len() as u64)
            .ok_or("too many rows")?;
        for row in rows.elements() {
            for (column, cell) in table.columns.elements().zip(&mut data.cells) {
                cell.add(row.element(column), table.options);
            }
        }
        Ok(())
    }))
}

pub fn rv_merge(tables: RvList<Table>) -> TaskFuture<Result<Table, String>> {
    Box::pin(worker(move || {
        let mut entries = tables.elements();
        let first = entries.next().ok_or("no tables to merge")?;
        // Never hold two locks. A repeated handle represents a second copy.
        let mut data = first.snapshot()?;
        for table in entries {
            if table.columns != first.columns || table.options != first.options {
                return Err("cannot combine different statistics selections or options".into());
            }
            let other = table.snapshot()?;
            data.rows = data.rows.checked_add(other.rows).ok_or("too many rows")?;
            for (a, b) in data.cells.iter_mut().zip(other.cells) {
                a.combine(b);
            }
        }
        Ok(Table {
            columns: first.columns,
            options: first.options,
            data: Arc::new(Mutex::new(data)),
        })
    }))
}

pub fn rv_ranked(
    table: Table,
    slot: u64,
    ascending: bool,
    limit: u64,
) -> TaskFuture<Result<RvList<Frequency>, String>> {
    Box::pin(worker(move || {
        if !table.options.counts {
            return Err("frequency tracking was disabled".into());
        }
        let mut items = {
            let data = table.data.lock().map_err(|e| e.to_string())?;
            let cell = data
                .cells
                .get(usize::try_from(slot).map_err(|_| "invalid column slot")?)
                .ok_or("invalid column slot")?;
            cell.counts
                .iter()
                .map(|(key, &count)| Frequency {
                    p_value: key.clone(),
                    p_count: count,
                })
                .collect::<Vec<_>>()
        };
        let order = |a: &Frequency, b: &Frequency| {
            let cmp = if ascending {
                a.p_count.cmp(&b.p_count)
            } else {
                b.p_count.cmp(&a.p_count)
            };
            cmp.then_with(|| a.p_value.cmp(&b.p_value))
        };
        if limit > 0 && limit < items.len() as u64 {
            items.select_nth_unstable_by(limit as usize, order);
            items.truncate(limit as usize);
        }
        items.sort_unstable_by(order);
        Ok(RvList::new(items))
    }))
}

// Only this module can access the copy consumed by the RustV scheduler.
// Snapshot under one lock before any parallel work is submitted.
mod host {
    use super::*;
    pub(crate) use crate::task::worker_limit as rv_worker_limit;

    pub(super) async fn rv_snapshot(mut table: Table) -> Result<(Table, u64, u64), String> {
        if !table.options.summarize {
            return Err("histograms do not track numeric summaries".into());
        }
        worker(move || {
            let data = table.snapshot()?;
            let rows = data.rows;
            let count = data.cells.len() as u64;
            table.data = Arc::new(Mutex::new(data));
            Ok((table, rows, count))
        })
        .await
    }

    fn summarize(table: Table, start: u64, count: u64) -> Result<RvList<Column>, String> {
        let cells = {
            let mut data = table.data.lock().map_err(|e| e.to_string())?;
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
            .map(|cell| cell.summary(table.options))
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
