// SPDX-License-Identifier: GPL-3.0-only
// Each generated module owns an instance of core/runtime/record_values.rv.
// Move the ordered fields between them without a JSON text round trip.
use super::rv__Record as Record;
use crate::json::record::{from_toml, Item, Pack, Unpack};

fn record(item: Item) -> Record {
    match item {
        Item::v_Absent => Record::v_Absent,
        Item::v_Unit => Record::v_Unit,
        Item::v_Flag(v) => Record::v_Flag(v),
        Item::v_Unsigned(v) => Record::v_Unsigned(v),
        Item::v_Signed(v) => Record::v_Signed(v),
        Item::v_Single(v) => Record::v_Single(v),
        Item::v_Real(v) => Record::v_Real(v),
        Item::v_String(v) => Record::v_String(v),
        Item::v_Array(items) => Record::v_Array(super::RvList::new(
            items.into_vec().into_iter().map(record).collect(),
        )),
        Item::v_Table(fields) => Record::v_Table(super::RvList::new(
            fields
                .into_vec()
                .into_iter()
                .map(|(k, v)| (k, record(v)))
                .collect(),
        )),
    }
}

pub(super) async fn rv_serialized<T: Pack>(value: T) -> Result<Record, String> {
    value.pack().map(record)
}

pub(super) async fn rv_deserialized<T: Unpack>(value: Record) -> Result<T, String> {
    from_toml(super::rv__dynamic_value(value, true).await)
}
