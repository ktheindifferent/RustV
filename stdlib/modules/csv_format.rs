// SPDX-License-Identifier: GPL-3.0-only
//! Shared by native streams and the in-memory browser SDK. Rows preserve
//! arbitrary bytes. Decoding a field as text is an explicit client decision.
use rustv_std::{worker, RvList};
use std::sync::Arc;

pub(crate) type Row = RvList<Arc<[u8]>>;
pub(crate) type Rows = RvList<Row>;

pub type Dialect = codec::rv_Dialect;

pub async fn rv_dialect() -> Dialect {
    codec::rv_dialect()
}

pub(crate) fn from_rows<T: Clone>(rows: codec::RvList<codec::RvList<T>>) -> RvList<RvList<T>> {
    RvList::new(
        rows.into_vec()
            .into_iter()
            .map(|row| RvList::new(row.into_vec()))
            .collect(),
    )
}

pub async fn rv_decode_rows(data: Arc<[u8]>, dialect: Dialect) -> Result<Rows, String> {
    worker(move || codec::rv_decode_rows(data, dialect).map(from_rows)).await
}

pub async fn rv_parse(input: String) -> Result<RvList<RvList<String>>, String> {
    worker(move || codec::rv_parse(input).map(from_rows)).await
}

pub async fn rv_encode_rows(rows: Rows, dialect: Dialect) -> Result<Arc<[u8]>, String> {
    worker(move || {
        let rows = rows
            .into_vec()
            .into_iter()
            .map(|row| codec::RvList::new(row.into_vec()))
            .collect();
        codec::rv_encode_rows(codec::RvList::new(rows), dialect)
    })
    .await
}

pub async fn rv_row(cells: RvList<String>) -> String {
    codec::rv_row(codec::RvList::new(cells.into_vec()))
}

pub async fn rv_align_tabs(data: Arc<[u8]>, width: u64, padding: u64) -> Result<Arc<[u8]>, String> {
    worker(move || codec::rv_align_tabs(data, width, padding)).await
}

#[allow(unused, nonstandard_style)]
#[forbid(unsafe_code)]
pub(crate) mod codec {
    include!(concat!(env!("RUSTV_CORE_DIR"), "/csv.rs"));
}

mod host {
    use std::sync::Arc;
    use unicode_width::UnicodeWidthChar;

    pub(super) fn rv_cell_width(data: Arc<[u8]>, start: u64, end: u64) -> u64 {
        let cell = &data[start as usize..end as usize];
        match std::str::from_utf8(cell) {
            Ok(text) => text.chars().map(|c| c.width().unwrap_or(0) as u64).sum(),
            Err(_) => cell.len() as u64,
        }
    }

    pub(super) fn rv_text_data(input: String) -> Arc<[u8]> {
        input.into_bytes().into()
    }

    pub(super) fn rv_spaces(count: u64) -> Arc<[u8]> {
        vec![b' '; count as usize].into()
    }
}
