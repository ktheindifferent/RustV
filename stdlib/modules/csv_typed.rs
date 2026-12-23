// SPDX-License-Identifier: GPL-3.0-only
//! Adapt compiler-generated records to the synchronous RustV codec.
use crate::csv_format::{codec, Dialect};
use rustv_std::RvList;
use std::sync::Arc;

pub use codec::{rv__Kind as Kind, rv__Value as Value};
pub type Encoded = Vec<Arc<[u8]>>;
pub struct Decoded(std::vec::IntoIter<Value>);

pub struct Column {
    name: &'static str,
    kind: Kind,
    optional: bool,
    defaulted: bool,
}

pub const fn column<T: Cell>(name: &'static str, defaulted: bool) -> Column {
    Column {
        name,
        kind: T::KIND,
        optional: T::OPTIONAL,
        defaulted,
    }
}

pub trait Record: Sized {
    const COLUMNS: &'static [Column];
    const ALIASES: &'static [(&'static str, &'static str)] = &[];
    const STRICT: bool = false;
    fn csv_fields(&self) -> Encoded;
    fn csv_record(row: Decoded) -> Result<Self, String>;
}

impl Decoded {
    pub fn read<T: Cell>(&mut self) -> Result<T, String> {
        T::decode(self.0.next().ok_or("CSV schema has too few columns")?)
    }

    pub fn read_or<T: Cell>(&mut self, default: fn() -> T) -> Result<T, String> {
        match self.0.next().ok_or("CSV schema has too few columns")? {
            Value::v_Missing => Ok(default()),
            value => T::decode(value),
        }
    }
}

// Only a scalar or one layer of Option may occupy a column. The codec
// checks each value against the declared width before narrowing its bits.
pub trait Cell: Sized {
    const KIND: Kind;
    const OPTIONAL: bool;
    fn encode(&self) -> Arc<[u8]>;
    fn decode(value: Value) -> Result<Self, String>;
}

macro_rules! cell {
    ($scalar:ty, $kind:expr, |$value:ident| $encode:expr, $pattern:pat => $decode:expr) => {
        impl Cell for $scalar {
            const KIND: Kind = $kind;
            const OPTIONAL: bool = false;
            fn encode(&self) -> Arc<[u8]> {
                let $value = self;
                Arc::from($encode.as_bytes())
            }
            fn decode(value: Value) -> Result<Self, String> {
                match value {
                    $pattern => Ok($decode),
                    _ => Err("CSV value does not match the declared column".into()),
                }
            }
        }
        impl Cell for Option<$scalar> {
            const KIND: Kind = $kind;
            const OPTIONAL: bool = true;
            fn encode(&self) -> Arc<[u8]> {
                self.as_ref().map_or_else(Arc::default, Cell::encode)
            }
            fn decode(value: Value) -> Result<Self, String> {
                match value {
                    Value::v_Missing | Value::v_Empty => Ok(None),
                    other => <$scalar>::decode(other).map(Some),
                }
            }
        }
    };
}

cell!(String, Kind::v_Text, |v| v, Value::v_String(s) => s);
cell!(bool, Kind::v_Boolean, |v| if *v { "true" } else { "false" }, Value::v_Flag(b) => b);
cell!(f32, Kind::v_Decimal(true), |v| codec::rv__float(v.to_bits() as u64, true),
      Value::v_Bits(bits) => f32::from_bits(bits as u32));
cell!(f64, Kind::v_Decimal(false), |v| codec::rv__float(v.to_bits(), false),
      Value::v_Bits(bits) => f64::from_bits(bits));

macro_rules! integers {
    ($signed:literal, $($t:ty),*) => {$(
        cell!($t, Kind::v_Integer(<$t>::BITS as u64, $signed),
              |v| codec::rv__integer(*v as u64, $signed), Value::v_Bits(bits) => bits as $t);
    )*};
}
integers!(true, i8, i16, i32, i64);
integers!(false, u8, u16, u32, u64);

pub(crate) fn column_names<T: Record>() -> codec::RvList<String> {
    codec::rv_columns(T::COLUMNS.len() as u64, |i| {
        T::COLUMNS[i as usize].name.to_owned()
    })
}

pub async fn rv_columns<T: Record>() -> RvList<String> {
    RvList::from_shared(column_names::<T>().into_shared())
}

pub(crate) fn schema<T: Record>() -> codec::rv__Schema {
    let fields = T::COLUMNS
        .iter()
        .map(|c| codec::rv__Field(c.name.to_owned(), c.kind, c.optional, c.defaulted))
        .collect();
    let aliases = T::ALIASES
        .iter()
        .map(|&(a, b)| (a.to_owned(), b.to_owned()))
        .collect();
    codec::rv__Schema(
        codec::RvList::new(fields),
        codec::RvList::new(aliases),
        T::STRICT,
    )
}

pub(crate) fn decode_record<T: Record>(values: codec::RvList<Value>) -> Result<T, String> {
    T::csv_record(Decoded(values.into_vec().into_iter()))
}

pub async fn rv_decode<T: Record + Clone>(text: String) -> Result<RvList<T>, String> {
    let rows = codec::rv_decode(text, schema::<T>(), decode_record::<T>)?;
    Ok(RvList::from_shared(rows.into_shared()))
}

pub async fn rv_decode_with<T: Record + Clone>(
    data: Arc<[u8]>,
    dialect: Dialect,
) -> Result<RvList<T>, String> {
    let rows = codec::rv_decode_with(data, dialect, schema::<T>(), decode_record::<T>)?;
    Ok(RvList::from_shared(rows.into_shared()))
}

pub async fn rv_encode<T: Record>(records: RvList<T>) -> Result<String, String> {
    let rows = records.as_slice();
    codec::rv_encode(column_names::<T>(), rows.len() as u64, |i| {
        codec::RvList::new(rows[i as usize].csv_fields())
    })
}

pub async fn rv_encode_with<T: Record>(
    records: RvList<T>,
    dialect: Dialect,
) -> Result<Arc<[u8]>, String> {
    let rows = records.as_slice();
    codec::rv_encode_with(
        column_names::<T>(),
        rows.len() as u64,
        |i| codec::RvList::new(rows[i as usize].csv_fields()),
        dialect,
    )
}
