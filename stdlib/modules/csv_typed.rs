// SPDX-License-Identifier: GPL-3.0-only
//! Fixed-column records for native streams and in-memory WebAssembly programs.
use crate::csv_format::{rv_dialect, Dialect};
use ::csv::{
    ByteRecord, DeserializeErrorKind, ErrorKind, QuoteStyle, ReaderBuilder, Terminator,
    WriterBuilder,
};
use rustv_std::RvList;
use serde::{de::DeserializeOwned, Serialize};
use std::collections::HashSet;
use std::sync::Arc;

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

/// A header name and whether its field is optional, in declaration order.
pub trait Record {
    const COLUMNS: &'static [(&'static str, bool)];
    /// Accepted input spelling and canonical output name.
    const ALIASES: &'static [(&'static str, &'static str)] = &[];
    const STRICT: bool = false;
}

// Only a single scalar or optional scalar can occupy a column. In particular
// a variable length sequence must never shift the following fields.
pub trait Cell {
    const OPTIONAL: bool;
}

macro_rules! cells {
    ($($scalar:ty),*) => {$(
        impl Cell for $scalar { const OPTIONAL: bool = false; }
        impl Cell for Option<$scalar> { const OPTIONAL: bool = true; }
    )*};
}
cells!(String, bool, u8, i8, u16, i16, u32, i32, u64, i64, f32, f64);

pub async fn rv_columns<T: Record>() -> RvList<String> {
    RvList::new(
        T::COLUMNS
            .iter()
            .map(|(name, _)| (*name).to_owned())
            .collect(),
    )
}

pub(crate) fn check_header<T: Record>(header: &ByteRecord) -> Result<(), String> {
    let mut seen = HashSet::with_capacity(header.len());
    for (i, bytes) in header.iter().enumerate() {
        let name = std::str::from_utf8(bytes)
            .map_err(|_| format!("CSV header column {}: expected UTF-8 text", i + 1))?;
        let canonical = T::ALIASES
            .iter()
            .find_map(|&(old, new)| (old == name).then_some(new))
            .unwrap_or(name);
        if T::STRICT && !T::COLUMNS.iter().any(|&(field, _)| field == canonical) {
            return Err(format!(
                "CSV header column {}: unknown field {name:?}",
                i + 1
            ));
        }
        if !seen.insert(canonical) {
            if T::ALIASES.is_empty() {
                return Err(format!("CSV header: duplicate column {name:?}"));
            }
            return Err(format!(
                "CSV header column {}: duplicate column {canonical:?} (including aliases)",
                i + 1
            ));
        }
    }
    for &(name, optional) in T::COLUMNS {
        if !optional && !seen.contains(name) {
            return Err(format!("CSV header: missing column {name:?}"));
        }
    }
    Ok(())
}

pub(crate) fn decode_record<T: Record + DeserializeOwned>(
    record: &ByteRecord,
    header: Option<&ByteRecord>,
) -> Result<T, String> {
    // The CSV parser tracks record numbers across quoted newlines. Count
    // the header as record 1, independently of physical line numbers.
    let number = record
        .position()
        .map_or(1, |pos| pos.record().saturating_add(1));
    let expected = header.map_or(T::COLUMNS.len(), ByteRecord::len);
    if record.len() != expected {
        return Err(format!(
            "CSV record {number}: expected {expected} columns, found {}",
            record.len()
        ));
    }
    record.deserialize(header).map_err(|error| {
        let ErrorKind::Deserialize { err, .. } = error.kind() else {
            return format!("CSV record {number}: {error}");
        };
        let mut field = String::new();
        if let Some(index) = err.field().and_then(|i| usize::try_from(i).ok()) {
            let name = match header {
                Some(labels) => labels.get(index).and_then(|b| std::str::from_utf8(b).ok()),
                None => T::COLUMNS.get(index).map(|&(name, _)| name),
            };
            field = name.map_or_else(
                || format!(" column {}", index + 1),
                |key| format!(" field {key:?}"),
            );
        }
        let reason = match err.kind() {
            DeserializeErrorKind::ParseInt(_) => "expected an integer".to_owned(),
            DeserializeErrorKind::ParseBool(_) => "expected true or false".to_owned(),
            DeserializeErrorKind::ParseFloat(_) => "expected a number".to_owned(),
            DeserializeErrorKind::InvalidUtf8(_) => "expected UTF-8 text".to_owned(),
            other => other.to_string(),
        };
        format!("CSV record {number}{field}: {reason}")
    })
}

fn decode<T: Record + DeserializeOwned + Clone>(
    bytes: &[u8],
    dialect: Dialect,
) -> Result<RvList<T>, String> {
    // Check width after reading so diagnostics are consistent across
    // delimiters, including a flexible reader used with a fixed record.
    let mut reader = dialect.reader()?.flexible(true).from_reader(bytes);
    let header = if dialect.p_headers {
        let labels = reader.byte_headers().map_err(|e| e.to_string())?;
        check_header::<T>(labels)?;
        Some(labels.clone())
    } else {
        None
    };
    let mut row = ByteRecord::new();
    let mut rows = Vec::new();
    while reader
        .read_byte_record(&mut row)
        .map_err(|e| e.to_string())?
    {
        rows.push(decode_record(&row, header.as_ref())?);
    }
    Ok(RvList::new(rows))
}

pub async fn rv_decode<T: Record + DeserializeOwned + Clone>(
    text: String,
) -> Result<RvList<T>, String> {
    decode(text.as_bytes(), rv_dialect().await)
}

pub async fn rv_decode_with<T: Record + DeserializeOwned + Clone>(
    data: Arc<[u8]>,
    dialect: Dialect,
) -> Result<RvList<T>, String> {
    decode(&data, dialect)
}

pub(crate) fn write_header<T: Record, W: std::io::Write>(
    writer: &mut ::csv::Writer<W>,
) -> Result<(), String> {
    writer
        .write_record(T::COLUMNS.iter().map(|&(name, _)| name))
        .map_err(|e| e.to_string())
}

fn encode<T: Record + Serialize>(records: RvList<T>, dialect: Dialect) -> Result<Vec<u8>, String> {
    let mut writer = dialect.writer()?.has_headers(false).from_writer(Vec::new());
    if dialect.p_headers {
        write_header::<T, _>(&mut writer)?;
    }
    for record in records.as_slice() {
        writer.serialize(record).map_err(|e| e.to_string())?;
    }
    writer.into_inner().map_err(|e| e.to_string())
}

pub async fn rv_encode<T: Record + Serialize>(records: RvList<T>) -> Result<String, String> {
    String::from_utf8(encode(records, rv_dialect().await)?).map_err(|e| e.to_string())
}

pub async fn rv_encode_with<T: Record + Serialize>(
    records: RvList<T>,
    dialect: Dialect,
) -> Result<Arc<[u8]>, String> {
    encode(records, dialect).map(Arc::from)
}
