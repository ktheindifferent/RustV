// SPDX-License-Identifier: GPL-3.0-only
//! Bridge already checked RustV cells to Arrow's typed column builders.
use super::{rv__Cell as Cell, rv__Kind as Kind, Failure, Field};
use arrow_array::builder::{
    ArrayBuilder, BooleanBuilder, Int64Builder, LargeListBuilder, LargeStringBuilder,
    StringBuilder, StructBuilder,
};
use arrow_schema::{DataType, FieldRef};
use std::sync::Arc;

pub(super) fn field(column: &Field) -> FieldRef {
    let ty = match column.p_kind {
        Kind::v_SmallText => DataType::Utf8,
        Kind::v_WideText => DataType::LargeUtf8,
        Kind::v_Integer => DataType::Int64,
        Kind::v_Boolean => DataType::Boolean,
        Kind::v_Record => DataType::Struct(column.p_members.as_slice().iter().map(field).collect()),
        Kind::v_Sequence => DataType::LargeList(field(&column.p_members.as_slice()[0])),
    };
    Arc::new(arrow_schema::Field::new(
        &column.p_name,
        ty,
        column.p_nullable,
    ))
}

pub(super) fn append(builder: &mut dyn ArrayBuilder, cell: &Cell) -> Result<(), Failure> {
    let slot = builder.as_any_mut();
    macro_rules! scalar {
        ($kind:ty, $variant:ident $(, $deref:tt)?) => {
            if let Some(out) = slot.downcast_mut::<$kind>() {
                match cell {
                    Cell::$variant(value) => out.append_value($($deref)? value),
                    Cell::v_Empty => out.append_null(),
                    _ => return Err("invalid Parquet scalar".into()),
                }
                return Ok(());
            }
        };
    }
    scalar!(StringBuilder, v_String);
    scalar!(LargeStringBuilder, v_String);
    scalar!(Int64Builder, v_Integer, *);
    scalar!(BooleanBuilder, v_Flag, *);
    if let Some(list) = slot.downcast_mut::<LargeListBuilder<Box<dyn ArrayBuilder>>>() {
        match cell {
            Cell::v_Empty => list.append(false),
            Cell::v_Children(values) => {
                for item in values.as_slice() {
                    append(list.values().as_mut(), item)?;
                }
                list.append(true);
            }
            _ => return Err("invalid Parquet list".into()),
        }
    } else if let Some(record) = slot.downcast_mut::<StructBuilder>() {
        match cell {
            Cell::v_Empty => {
                // A missing parent masks every child. Its child buffers
                // still need a physical slot, even for required fields.
                for child in record.field_builders_mut() {
                    append(child.as_mut(), &Cell::v_Empty)?;
                }
                record.append(false);
            }
            Cell::v_Children(values) if values.as_slice().len() == record.num_fields() => {
                for (child, value) in record
                    .field_builders_mut()
                    .iter_mut()
                    .zip(values.as_slice())
                {
                    append(child.as_mut(), value)?;
                }
                record.append(true);
            }
            _ => return Err("invalid Parquet record".into()),
        }
    } else {
        return Err("unsupported Parquet column builder".into());
    }
    Ok(())
}
