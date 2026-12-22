// SPDX-License-Identifier: GPL-3.0-only
//! Fixed-column records for native streams and in-memory WebAssembly programs.
use crate::csv_format::{codec, rv_dialect, Dialect};
use ::csv::{ByteRecord, DeserializeErrorKind, ErrorKind};
use rustv_std::RvList;
use serde::de::DeserializeOwned;
use std::collections::HashSet;
use std::sync::Arc;

/// One field per column, produced by a compiler-generated record adapter.
pub type Encoded = Vec<Arc<[u8]>>;

/// A header name and whether its field is optional, in declaration order.
pub trait Record {
    const COLUMNS: &'static [(&'static str, bool)];
    /// Accepted input spelling and canonical output name.
    const ALIASES: &'static [(&'static str, &'static str)] = &[];
    const STRICT: bool = false;
    fn csv_fields(&self) -> Encoded;
}

// Only a single scalar or optional scalar can occupy a column. In particular
// a variable length sequence must never shift the following fields.
pub trait Cell {
    const OPTIONAL: bool;
    fn encode(&self) -> Arc<[u8]>;
}

macro_rules! cell {
    ($scalar:ty, |$value:ident| $encode:expr) => {
        impl Cell for $scalar {
            const OPTIONAL: bool = false;
            fn encode(&self) -> Arc<[u8]> {
                let $value = self;
                Arc::from($encode.as_bytes())
            }
        }
        impl Cell for Option<$scalar> {
            const OPTIONAL: bool = true;
            fn encode(&self) -> Arc<[u8]> {
                self.as_ref().map_or_else(Arc::default, Cell::encode)
            }
        }
    };
}

cell!(String, |v| v);
cell!(bool, |v| if *v { "true" } else { "false" });
cell!(f32, |v| codec::rv__float(v.to_bits() as u64, true));
cell!(f64, |v| codec::rv__float(v.to_bits(), false));

macro_rules! integers {
    ($signed:literal, $($t:ty),*) => {$(
        cell!($t, |v| codec::rv__integer(*v as u64, $signed));
    )*};
}
integers!(true, i8, i16, i32, i64);
integers!(false, u8, u16, u32, u64);

pub(crate) fn column_names<T: Record>() -> Vec<String> {
    T::COLUMNS
        .iter()
        .map(|(name, _)| (*name).to_owned())
        .collect()
}

pub async fn rv_columns<T: Record>() -> RvList<String> {
    RvList::new(column_names::<T>())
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
    bytes: Arc<[u8]>,
    mut dialect: Dialect,
) -> Result<RvList<T>, String> {
    // Check width after reading so diagnostics are consistent across
    // delimiters, including a flexible reader used with a fixed record.
    dialect.p_flexible = true;
    let headers = dialect.p_headers;
    let format = codec::rv__input(dialect)?;
    let mut reader = codec::rv__supply(codec::rv__decoder(format), bytes, true);
    let header = if headers {
        reader = codec::rv__scan(reader);
        let labels = ByteRecord::from_iter(reader.p_fields.as_slice());
        check_header::<T>(&labels)?;
        Some(labels)
    } else {
        None
    };
    let mut rows = Vec::new();
    loop {
        reader = codec::rv__scan(reader);
        if !reader.p_ready {
            break;
        }
        let mut row = ByteRecord::from_iter(reader.p_fields.as_slice());
        let mut position = ::csv::Position::new();
        position.set_record(reader.p_start.p_record);
        row.set_position(Some(position));
        rows.push(decode_record(&row, header.as_ref())?);
    }
    Ok(RvList::new(rows))
}

pub async fn rv_decode<T: Record + DeserializeOwned + Clone>(
    text: String,
) -> Result<RvList<T>, String> {
    decode(text.into_bytes().into(), rv_dialect().await)
}

pub async fn rv_decode_with<T: Record + DeserializeOwned + Clone>(
    data: Arc<[u8]>,
    dialect: Dialect,
) -> Result<RvList<T>, String> {
    decode(data, dialect)
}

fn encode<T: Record>(records: RvList<T>, dialect: Dialect) -> Result<Vec<u8>, String> {
    let mut data = Vec::new();
    codec::rv__encode_records(
        dialect,
        codec::RvList::new(column_names::<T>()),
        records.as_slice().len() as u64,
        |i| codec::RvList::new(records.as_slice()[i as usize].csv_fields()),
        |line| {
            data.extend_from_slice(&line);
            Ok(())
        },
    )?;
    Ok(data)
}

pub async fn rv_encode<T: Record>(records: RvList<T>) -> Result<String, String> {
    String::from_utf8(encode(records, rv_dialect().await)?).map_err(|e| e.to_string())
}

pub async fn rv_encode_with<T: Record>(
    records: RvList<T>,
    dialect: Dialect,
) -> Result<Arc<[u8]>, String> {
    encode(records, dialect).map(Arc::from)
}
