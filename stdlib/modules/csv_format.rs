// SPDX-License-Identifier: GPL-3.0-only
//! Shared by native streams and the in-memory browser SDK. Rows preserve
//! arbitrary bytes. Decoding a field as text is an explicit client decision.
use ::csv::{ByteRecord, QuoteStyle, ReaderBuilder, Terminator, WriterBuilder};
use rustv_std::{worker, RvList};
use std::sync::Arc;

pub(crate) type Row = RvList<Arc<[u8]>>;
pub(crate) type Rows = RvList<Row>;

pub type Dialect = codec::rv_Dialect;

pub async fn rv_dialect() -> Dialect {
    codec::rv_dialect()
}

fn byte(value: u64) -> Result<u8, String> {
    value
        .try_into()
        .map_err(|_| format!("CSV control byte {value} exceeds 255"))
}

impl Dialect {
    pub(crate) fn reader(&self) -> Result<ReaderBuilder, String> {
        let mut builder = ReaderBuilder::new();
        builder
            .has_headers(self.p_headers)
            .flexible(self.p_flexible)
            .delimiter(byte(self.p_delimiter)?)
            .quote(byte(self.p_quote)?)
            .quoting(self.p_quoting)
            .double_quote(self.p_double_quote)
            .escape(self.p_escape.map(byte).transpose()?);
        if let Some(end) = self.p_record_end {
            builder.terminator(Terminator::Any(byte(end)?));
        }
        Ok(builder)
    }

    pub(crate) fn writer(&self) -> Result<WriterBuilder, String> {
        let style = match self.p_quote_style.as_str() {
            "necessary" => QuoteStyle::Necessary,
            "always" => QuoteStyle::Always,
            "never" => QuoteStyle::Never,
            "non_numeric" => QuoteStyle::NonNumeric,
            _ => return Err("unknown CSV quote style".into()),
        };
        let terminator = match self.p_record_end {
            Some(end) => Terminator::Any(byte(end)?),
            None if self.p_crlf => Terminator::CRLF,
            None => Terminator::Any(b'\n'),
        };
        let mut builder = WriterBuilder::new();
        builder
            .buffer_capacity(32768)
            .flexible(self.p_flexible)
            .delimiter(byte(self.p_delimiter)?)
            .quote(byte(self.p_quote)?)
            .quote_style(if self.p_quoting {
                style
            } else {
                QuoteStyle::Never
            })
            .double_quote(self.p_double_quote)
            .escape(byte(self.p_escape.unwrap_or(92))?)
            .terminator(terminator);
        Ok(builder)
    }
}

pub(crate) fn fields(record: &ByteRecord) -> Row {
    RvList::new(record.iter().map(Arc::from).collect())
}

pub async fn rv_decode_rows(data: Arc<[u8]>, dialect: Dialect) -> Result<Rows, String> {
    let mut input = dialect.reader()?.from_reader(&*data);
    let mut row = ByteRecord::new();
    let mut rows = Vec::new();
    while input
        .read_byte_record(&mut row)
        .map_err(|e| e.to_string())?
    {
        rows.push(fields(&row));
    }
    Ok(RvList::new(rows))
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

    pub(super) fn rv_spaces(count: u64) -> Arc<[u8]> {
        vec![b' '; count as usize].into()
    }
}
