// SPDX-License-Identifier: GPL-3.0-only
//! Expose Arrow's physical values and container boundaries to the RustV
//! renderer, including logical types not produced by the small writer API.
use crate::{rv__Part as Part, Failure};
use arrow_array::{
    cast::AsArray, temporal_conversions as time, types::*, Array, ArrayRef, FixedSizeBinaryArray,
    RecordBatch,
};
use arrow_schema::{DataType as Ty, IntervalUnit, TimeUnit as Unit};
use std::sync::Arc;

pub(super) fn row(batch: &RecordBatch, index: usize) -> Result<Vec<Part>, Failure> {
    let mut parts = vec![Part::v_Object];
    for (field, array) in batch.schema().fields().iter().zip(batch.columns()) {
        parts.push(Part::v_Key(field.name().clone()));
        visit(&mut parts, array.as_ref(), index, 1)?;
    }
    parts.push(Part::v_EndObject);
    Ok(parts)
}

fn string(array: &dyn Array, i: usize) -> Result<String, Failure> {
    Ok(match array.data_type() {
        Ty::Utf8 => array.as_string::<i32>().value(i),
        Ty::LargeUtf8 => array.as_string::<i64>().value(i),
        Ty::Utf8View => array.as_string_view().value(i),
        _ => return Err("Parquet map keys must be strings".into()),
    }
    .to_owned())
}

fn list(out: &mut Vec<Part>, array: ArrayRef, depth: usize) -> Result<(), Failure> {
    out.push(Part::v_Array);
    for i in 0..array.len() {
        visit(out, array.as_ref(), i, depth + 1)?;
    }
    out.push(Part::v_EndArray);
    Ok(())
}

fn visit(out: &mut Vec<Part>, array: &dyn Array, i: usize, depth: usize) -> Result<(), Failure> {
    if depth > 127 {
        return Err("Parquet value exceeds JSON nesting limit".into());
    }
    if array.is_null(i) {
        out.push(Part::v_Null);
        return Ok(());
    }
    macro_rules! get {
        ($kind:ty) => {
            array.as_primitive::<$kind>().value(i)
        };
    }
    macro_rules! decimal {
        ($kind:ty, $scale:expr) => {
            Part::v_Decimal(
                get!($kind).to_string(),
                $scale.unsigned_abs().into(),
                *$scale < 0,
            )
        };
    }
    macro_rules! stamp {
        ($kind:ty, $zone:expr) => {{
            let raw = get!($kind);
            if let Some(name) = $zone {
                let dt = time::as_datetime_with_timezone::<$kind>(raw, name.parse()?)
                    .ok_or("invalid zoned timestamp")?;
                Part::v_String(dt.to_rfc3339_opts(chrono::SecondsFormat::AutoSi, true))
            } else {
                let dt = time::as_datetime::<$kind>(raw).ok_or("invalid timestamp")?;
                Part::v_String(format!("{dt:?}"))
            }
        }};
    }
    macro_rules! temporal {
        ($kind:ty, $convert:ident) => {{
            let dt = time::$convert(get!($kind)).ok_or("invalid Parquet date or time")?;
            Part::v_String(format!("{dt:?}"))
        }};
    }
    let value = match array.data_type() {
        Ty::Null => Part::v_Null,
        Ty::Boolean => Part::v_Boolean(array.as_boolean().value(i)),
        Ty::Int8 => Part::v_Signed(get!(Int8Type).into()),
        Ty::Int16 => Part::v_Signed(get!(Int16Type).into()),
        Ty::Int32 => Part::v_Signed(get!(Int32Type).into()),
        Ty::Int64 => Part::v_Signed(get!(Int64Type)),
        Ty::UInt8 => Part::v_Unsigned(get!(UInt8Type).into()),
        Ty::UInt16 => Part::v_Unsigned(get!(UInt16Type).into()),
        Ty::UInt32 => Part::v_Unsigned(get!(UInt32Type).into()),
        Ty::UInt64 => Part::v_Unsigned(get!(UInt64Type)),
        Ty::Float16 => Part::v_Single(get!(Float16Type).to_f32()),
        Ty::Float32 => Part::v_Single(get!(Float32Type)),
        Ty::Float64 => Part::v_Real(get!(Float64Type)),
        Ty::Decimal32(_, scale) => decimal!(Decimal32Type, scale),
        Ty::Decimal64(_, scale) => decimal!(Decimal64Type, scale),
        Ty::Decimal128(_, scale) => decimal!(Decimal128Type, scale),
        Ty::Decimal256(_, scale) => decimal!(Decimal256Type, scale),
        Ty::Utf8 | Ty::LargeUtf8 | Ty::Utf8View => Part::v_String(string(array, i)?),
        Ty::Binary => Part::v_Binary(Arc::from(array.as_binary::<i32>().value(i))),
        Ty::LargeBinary => Part::v_Binary(Arc::from(array.as_binary::<i64>().value(i))),
        Ty::BinaryView => Part::v_Binary(Arc::from(array.as_binary_view().value(i))),
        Ty::FixedSizeBinary(_) => {
            let bytes = array
                .as_any()
                .downcast_ref::<FixedSizeBinaryArray>()
                .ok_or("invalid fixed binary array")?
                .value(i);
            Part::v_Binary(Arc::from(bytes))
        }
        Ty::List(_) => return list(out, array.as_list::<i32>().value(i), depth),
        Ty::LargeList(_) => return list(out, array.as_list::<i64>().value(i), depth),
        Ty::ListView(_) => return list(out, array.as_list_view::<i32>().value(i), depth),
        Ty::LargeListView(_) => return list(out, array.as_list_view::<i64>().value(i), depth),
        Ty::FixedSizeList(_, _) => return list(out, array.as_fixed_size_list().value(i), depth),
        Ty::Struct(fields) => {
            out.push(Part::v_Object);
            for (field, child) in fields.iter().zip(array.as_struct().columns()) {
                out.push(Part::v_Key(field.name().clone()));
                visit(out, child.as_ref(), i, depth + 1)?;
            }
            Part::v_EndObject
        }
        Ty::Map(_, _) => {
            let map = array.as_map();
            let offsets = map.value_offsets();
            out.push(Part::v_Object);
            for at in offsets[i] as usize..offsets[i + 1] as usize {
                if map.entries().is_null(at) || map.keys().is_null(at) {
                    return Err("null Parquet map entry or key".into());
                }
                out.push(Part::v_Key(string(map.keys().as_ref(), at)?));
                visit(out, map.values().as_ref(), at, depth + 1)?;
            }
            Part::v_EndObject
        }
        Ty::Dictionary(_, _) => {
            return arrow_array::downcast_dictionary_array! {
                array => {
                    let key = array.key(i).ok_or("invalid dictionary key")?;
                    visit(out, array.values().as_ref(), key, depth + 1)
                }
                _ => Err("invalid dictionary type".into())
            }
        }
        Ty::RunEndEncoded(_, _) => {
            return arrow_array::downcast_run_array! {
                array => {
                    visit(out, array.values().as_ref(), array.get_physical_index(i), depth + 1)
                }
                _ => Err("invalid run type".into())
            }
        }
        Ty::Date32 => {
            let date = time::date32_to_datetime(get!(Date32Type))
                .ok_or("invalid date")?
                .date();
            Part::v_String(format!("{date:?}"))
        }
        Ty::Date64 => temporal!(Date64Type, date64_to_datetime),
        Ty::Time32(Unit::Second) => temporal!(Time32SecondType, time32s_to_time),
        Ty::Time32(Unit::Millisecond) => temporal!(Time32MillisecondType, time32ms_to_time),
        Ty::Time64(Unit::Microsecond) => temporal!(Time64MicrosecondType, time64us_to_time),
        Ty::Time64(Unit::Nanosecond) => temporal!(Time64NanosecondType, time64ns_to_time),
        Ty::Timestamp(Unit::Second, zone) => stamp!(TimestampSecondType, zone),
        Ty::Timestamp(Unit::Millisecond, zone) => stamp!(TimestampMillisecondType, zone),
        Ty::Timestamp(Unit::Microsecond, zone) => stamp!(TimestampMicrosecondType, zone),
        Ty::Timestamp(Unit::Nanosecond, zone) => stamp!(TimestampNanosecondType, zone),
        Ty::Duration(unit) => {
            let duration = match unit {
                Unit::Second => time::try_duration_s_to_duration(get!(DurationSecondType)),
                Unit::Millisecond => {
                    time::try_duration_ms_to_duration(get!(DurationMillisecondType))
                }
                Unit::Microsecond => {
                    Some(time::duration_us_to_duration(get!(DurationMicrosecondType)))
                }
                Unit::Nanosecond => {
                    Some(time::duration_ns_to_duration(get!(DurationNanosecondType)))
                }
            };
            Part::v_String(duration.map_or_else(|| "<invalid>".into(), |d| d.to_string()))
        }
        Ty::Interval(IntervalUnit::YearMonth) => {
            Part::v_Interval(get!(IntervalYearMonthType).into(), 0, 0, 0)
        }
        Ty::Interval(IntervalUnit::DayTime) => {
            let n = get!(IntervalDayTimeType);
            Part::v_Interval(0, n.days.into(), n.milliseconds.into(), 3)
        }
        Ty::Interval(IntervalUnit::MonthDayNano) => {
            let n = get!(IntervalMonthDayNanoType);
            Part::v_Interval(n.months.into(), n.days.into(), n.nanoseconds, 9)
        }
        other => return Err(format!("unsupported Parquet value type {other}").into()),
    };
    out.push(value);
    Ok(())
}
