// SPDX-License-Identifier: GPL-3.0-only
//! Ordered TOML documents, reusable paths, and copy-on-write edits.
//! JSON text streams directly out of the original tree so key order, dates
//! and signed integers survive without converting through a sorted map.
use super::{inline, queries::rv__Step as Step, Query};
use serde::ser::{Serialize, Serializer};
use std::sync::Arc;
use toml_edit::{DocumentMut, InlineTable, Item, Table, Value};

#[derive(Clone)]
pub struct Document(Arc<DocumentMut>);

impl Query {
    fn steps(&self) -> &[Step] {
        self.p_steps.as_slice()
    }
}

pub async fn rv_document(source: String) -> Result<Document, String> {
    source
        .parse::<DocumentMut>()
        .map(|doc| Document(Arc::new(doc)))
        .map_err(|e| e.to_string())
}

pub async fn rv_render(doc: Document) -> String {
    doc.0.to_string()
}

fn find<'a>(doc: &'a Document, query: &Query) -> Option<&'a Item> {
    query
        .steps()
        .iter()
        .try_fold(doc.0.as_item(), |item, step| match step {
            Step::v_Name(key) => item.get(key.as_str()),
            Step::v_Index(i) => item.get(*i as usize),
        })
}

pub async fn rv_get_text(doc: Document, query: Query) -> Option<String> {
    find(&doc, &query)?.as_str().map(str::to_owned)
}

struct Ordered<'a>(&'a Item);
struct Scalar<'a>(&'a Value);

impl Serialize for Ordered<'_> {
    fn serialize<S: Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        match self.0 {
            Item::None => out.serialize_none(),
            Item::Value(value) => Scalar(value).serialize(out),
            Item::Table(table) => out.collect_map(table.iter().map(|(k, v)| (k, Ordered(v)))),
            Item::ArrayOfTables(tables) => {
                out.collect_seq((0..tables.len()).map(|i| Ordered(&self.0[i])))
            }
        }
    }
}

impl Serialize for Scalar<'_> {
    fn serialize<S: Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        match self.0 {
            Value::Integer(n) => out.serialize_i64(*n.value()),
            Value::Float(n) => out.serialize_f64(*n.value()),
            Value::String(s) => out.serialize_str(s.value()),
            Value::Boolean(b) => out.serialize_bool(*b.value()),
            Value::Datetime(d) => out.collect_str(d.value()),
            Value::Array(a) => out.collect_seq(a.iter().map(Scalar)),
            Value::InlineTable(t) => out.collect_map(t.iter().map(|(k, v)| (k, Scalar(v)))),
        }
    }
}

pub async fn rv_get_json(doc: Document, query: Query) -> Result<Option<String>, String> {
    find(&doc, &query)
        .map(|item| serde_json::to_string(&Ordered(item)).map_err(|e| e.to_string()))
        .transpose()
}

/// Return a valid TOML fragment with the selected item's ancestors. An
/// indexed array keeps just the selected element, including nested tables.
pub async fn rv_fragment(mut doc: Document, query: Query) -> Option<String> {
    let mut item = Arc::make_mut(&mut doc.0).as_item_mut();
    for step in query.steps().iter() {
        match step {
            Step::v_Name(key) => {
                match item {
                    Item::Table(t) => t.retain(|k, _| k == key),
                    Item::Value(Value::InlineTable(t)) => t.retain(|k, _| k == key),
                    _ => return None,
                }
                // get_mut inserts a missing table field. Check before using it.
                item.get(key.as_str())?;
                item = item.get_mut(key.as_str())?;
            }
            Step::v_Index(index) => {
                let mut i = 0..;
                match item {
                    Item::ArrayOfTables(a) => a.retain(|_| i.next() == Some(*index)),
                    Item::Value(Value::Array(a)) => a.retain(|_| i.next() == Some(*index)),
                    _ => return None,
                }
                item = item.get_mut(0)?;
            }
        }
    }
    Some(doc.0.to_string())
}

fn set(mut doc: Document, query: Query, mut value: Value) -> Result<Document, String> {
    if query.steps().is_empty() {
        return Err("cannot replace a TOML document with a value".into());
    }
    let mut item = Arc::make_mut(&mut doc.0).as_item_mut();
    let mut is_inline = false;
    for (depth, step) in query.steps().iter().enumerate() {
        match step {
            Step::v_Index(i) => {
                if item.is_array() {
                    is_inline = true;
                } else if !item.is_array_of_tables() {
                    return Err("numeric index into non-array".into());
                } else if depth + 1 == query.steps().len() {
                    return Err("an array of tables requires a table at this index".into());
                }
                item = item
                    .get_mut(*i as usize)
                    .ok_or("array index out of bounds")?;
            }
            Step::v_Name(key) => {
                if item.is_inline_table() {
                    is_inline = true;
                } else if !item.is_table() {
                    // A path through a missing field or a scalar creates a
                    // table. Values inside an inline collection must stay inline.
                    *item = if is_inline {
                        Item::Value(Value::InlineTable(InlineTable::new()))
                    } else {
                        Item::Table(Table::new())
                    };
                }
                item = item.get_mut(key.as_str()).ok_or("expected a TOML table")?;
            }
        }
    }
    if let Some(previous) = item.as_value() {
        *value.decor_mut() = previous.decor().clone();
    }
    *item = Item::Value(value);
    Ok(doc)
}

pub async fn rv_set_text(doc: Document, query: Query, value: String) -> Result<Document, String> {
    set(doc, query, Value::from(value))
}

pub async fn rv_set_json(
    doc: Document,
    query: Query,
    value: serde_json::Value,
) -> Result<Document, String> {
    set(doc, query, inline(&value)?)
}

/// Missing fields are a no-op. Numeric steps must address the correct
/// container and never create holes in an array.
pub async fn rv_remove(mut doc: Document, query: Query) -> Result<Document, String> {
    let (last, parents) = query
        .steps()
        .split_last()
        .ok_or("cannot remove the document root")?;
    if find(&doc, &query).is_none() {
        return Ok(doc);
    }
    let mut item = Arc::make_mut(&mut doc.0).as_item_mut();
    for step in parents {
        item = match step {
            Step::v_Name(key) => item.get_mut(key.as_str()),
            Step::v_Index(index) => item.get_mut(*index as usize),
        }
        .ok_or("invalid TOML path")?;
    }
    match last {
        Step::v_Name(key) => {
            item.as_table_like_mut()
                .ok_or("expected a TOML table")?
                .remove(key);
        }
        Step::v_Index(i) => match item {
            Item::ArrayOfTables(a) => {
                a.remove(*i as usize);
            }
            Item::Value(Value::Array(a)) => {
                a.remove(*i as usize);
            }
            _ => return Err("numeric index into non-array".into()),
        },
    }
    Ok(doc)
}
