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
            .map(|row| RvList::from_shared(row.into_shared()))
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
            .map(|row| codec::RvList::from_shared(row.into_shared()))
            .collect();
        codec::rv_encode_rows(codec::RvList::new(rows), dialect)
    })
    .await
}

pub async fn rv_row(cells: RvList<String>) -> String {
    codec::rv_row(codec::RvList::from_shared(cells.into_shared()))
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
    pub(super) use crate::unicode::shared::rv__tab_width as rv_cell_width;

    pub(super) fn rv_text_data(input: String) -> Arc<[u8]> {
        input.into_bytes().into()
    }

    pub(super) fn rv_encoded_text(output: Arc<[u8]>) -> Result<String, String> {
        std::str::from_utf8(&output)
            .map(str::to_owned)
            .map_err(|e| e.to_string())
    }

    pub(super) fn rv_spaces(count: u64) -> Arc<[u8]> {
        vec![b' '; count as usize].into()
    }
}
