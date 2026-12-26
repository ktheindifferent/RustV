// SPDX-License-Identifier: GPL-3.0-only
//! Connect the RustV typed reader and ordered writer to generated field
//! types. The cursor owns delimiters, key policy, positions and numeric
//! widths. Callbacks move a completed value into its destination.
pub(crate) use super::values::rv__Record as Item;
use super::{syntax as rv, Node, Value};
use rustv_std::RvList;
use std::path::PathBuf;

pub type Layout = rv::rv__BindLayout;
pub type Written = Result<Item, String>;
pub type Decoded<T> = Result<(T, u64), rv::rv__Read>;
type End = Result<u64, rv::rv__Read>;

type Page<'a> = &'a dyn Fn(bool) -> Result<Option<rv::rv__Source>, String>;

#[cfg(feature = "full")]
#[path = "record_pages.rs"]
mod snapshots;
#[cfg(feature = "full")]
pub(crate) use snapshots::read_pages;

#[cfg(feature = "full")]
use std::io::Write;

pub trait Pack {
    fn pack(&self) -> Written;

    #[cfg(feature = "full")]
    fn write(&self, out: &mut dyn Write) -> Result<(), String> {
        snapshots::scalar(out, self.pack()?)
    }
}

pub trait Unpack: Sized {
    fn unpack(input: Reader) -> Decoded<Self>;

    fn absent() -> Option<Self> {
        None
    }
}

// Names use their current spelling on output. Wire aliases only belong
// to the lookup table and never increase the number of positional slots.
pub fn layout(label: &str, fields: &[&str], keys: &[(&str, u64)], strict: bool) -> Layout {
    rv::rv__bind_layout(
        label.to_owned(),
        rv::RvList::new(fields.iter().map(|s| (*s).to_owned()).collect()),
        rv::RvList::new(keys.iter().map(|&(s, i)| (s.to_owned(), i)).collect()),
        strict,
    )
}

// A generated record visits its fields once in declaration order. JSON
// and TOML can collect a tree, while a snapshot consumes fields as they
// arrive. The selected output owns the separators and nested containers.
pub trait Visit {
    fn visit(&self, row: &mut dyn Row) -> Result<(), String>;
}

pub trait Row {
    fn field(&mut self, name: &str, field: &dyn Pack) -> Result<(), String>;
}

#[derive(Default)]
struct Object(Vec<(String, Item)>);

impl Row for Object {
    fn field(&mut self, name: &str, field: &dyn Pack) -> Result<(), String> {
        self.0.push((name.to_owned(), field.pack()?));
        Ok(())
    }
}

impl Object {
    fn finish(self) -> Written {
        Ok(Item::v_Table(RvList::new(self.0)))
    }
}

impl<T: Visit> Pack for T {
    fn pack(&self) -> Written {
        let mut object = Object::default();
        self.visit(&mut object)?;
        object.finish()
    }

    #[cfg(feature = "full")]
    fn write(&self, out: &mut dyn Write) -> Result<(), String> {
        snapshots::object(out, self)
    }
}

fn status(report: rv::rv__Read) -> End {
    if report.p_issue.is_some() {
        Err(report)
    } else {
        Ok(report.p_at)
    }
}

fn complete(end: End) -> rv::rv__Read {
    match end {
        Ok(at) => rv::rv__bind_ok(at),
        Err(report) => report,
    }
}

// A typed TOML tree can contain non-finite numbers until a field
// explicitly requests the dynamic JSON view.
pub struct Reader<'a>(rv::rv__Binding, bool, Page<'a>);

pub struct Fields {
    layout: &'static Layout,
    named: bool,
    end: u64,
}

impl Fields {
    pub fn position(&self) -> u64 {
        self.end
    }

    pub fn required<T: Unpack>(&self, slot: u64, field: Option<T>) -> Result<T, rv::rv__Read> {
        if let Some(value) = field {
            return Ok(value);
        }
        if self.named {
            if let Some(value) = T::absent() {
                return Ok(value);
            }
        }
        Err(rv::rv__bind_absent(
            self.layout.clone(),
            slot,
            self.named,
            self.end,
        ))
    }
}

impl Reader<'_> {
    // The caller can reuse its input after an error. Publish the typed
    // value only when the callback has returned successfully.
    pub fn slot<T: Unpack>(self, field: &mut Option<T>) -> End {
        let (value, end) = T::unpack(self)?;
        *field = Some(value);
        Ok(end)
    }

    pub fn fields(
        self,
        layout: &'static Layout,
        mut bind: impl FnMut(u64, Self) -> End,
    ) -> Result<Fields, rv::rv__Read> {
        self.read_fields(layout, &mut bind)
    }

    // Share the RustV cursor across all layouts in a program. Only the
    // destination for each completed field depends on the record type.
    fn read_fields(
        self,
        layout: &'static Layout,
        bind: &mut dyn FnMut(u64, Self) -> End,
    ) -> Result<Fields, rv::rv__Read> {
        let named = rv::rv__bind_shape(self.0.clone()) == u64::from(b'{');
        let report = rv::rv__bind_fields(self.2, self.0, layout.clone(), |slot, input| {
            complete(bind(slot, Self(input, self.1, self.2)))
        });
        Ok(Fields {
            layout,
            named,
            end: status(report)?,
        })
    }

    fn atom(self, kind: &str) -> Decoded<Value> {
        let bound = rv::rv__bind_scalar(self.2, self.0, kind.to_owned());
        Ok((bound.p_value, status(bound.p_report)?))
    }

    fn entries(self, bind: &mut dyn FnMut(bool, bool, Self) -> (rv::rv__Read, bool)) -> End {
        status(rv::rv__bind_entries(self.2, self.0, |key, named, input| {
            bind(key, named, Self(input, self.1, self.2))
        }))
    }

    fn outcome(self, bind: &mut dyn FnMut(bool, Self) -> End) -> End {
        status(rv::rv__bind_result(self.2, self.0, |ok, input| {
            complete(bind(ok, Self(input, self.1, self.2)))
        }))
    }

    fn sequence(self, expected: &str, limit: u64, bind: &mut dyn FnMut(u64, Self) -> End) -> End {
        status(rv::rv__bind_group(
            self.2,
            self.0,
            expected.to_owned(),
            false,
            limit,
            |_, i, _, input| complete(bind(i, Self(input, self.1, self.2))),
        ))
    }
}

pub(super) fn source<T: Unpack>(
    value: &mut Option<T>,
    src: rv::rv__Source,
    at: u64,
) -> rv::rv__Read {
    complete(Reader(rv::rv__bind_source(src, at), false, &rv::rv__bind_fixed).slot(value))
}

pub(super) fn tree<T: Unpack>(value: &mut Option<T>, item: Value) -> rv::rv__Read {
    complete(Reader(rv::rv__bind_tree(item), false, &rv::rv__bind_fixed).slot(value))
}

#[cfg(not(target_family = "wasm"))]
pub(crate) fn from_toml<T: Unpack>(tree: Value) -> Result<T, String> {
    let mut value = None;
    rv::rv_from_value(tree, |item| {
        complete(Reader(rv::rv__bind_tree(item), true, &rv::rv__bind_fixed).slot(&mut value))
    })?;
    Ok(value.expect("successful TOML conversion"))
}

macro_rules! integer {
    ($kind:ty, $name:literal, $tag:ident) => {
        impl Pack for $kind {
            fn pack(&self) -> Written {
                Ok(Item::$tag((*self).into()))
            }
        }
        impl Unpack for $kind {
            fn unpack(input: Reader) -> Decoded<Self> {
                let (value, end) = input.atom($name)?;
                // Width and sign have both been checked by _bind_integer.
                let n = match value.p_node {
                    Node::v_Unsigned(n) => n as Self,
                    Node::v_Negative(n) => n as Self,
                    _ => unreachable!(),
                };
                Ok((n, end))
            }
        }
    };
}

integer!(u8, "u8", v_Unsigned);
integer!(u16, "u16", v_Unsigned);
integer!(u32, "u32", v_Unsigned);
integer!(u64, "int", v_Unsigned);
integer!(i8, "i8", v_Signed);
integer!(i16, "i16", v_Signed);
integer!(i32, "i32", v_Signed);
integer!(i64, "i64", v_Signed);

macro_rules! scalar {
    ($kind:ty, $name:literal, $out:ident, $tag:ident, $convert:expr $(, $send:expr)?) => {
        impl Pack for $kind {
            fn pack(&self) -> Written {
                Ok(Item::$out(self.clone()))
            }
            $(
                #[cfg(feature = "full")]
                fn write(&self,out:&mut dyn Write) -> Result<(),String> {
                    $send(out,self)
                }
            )?
        }
        impl Unpack for $kind {
            fn unpack(input: Reader) -> Decoded<Self> {
                let (value, end) = input.atom($name)?;
                let Node::$tag(n) = value.p_node else {
                    unreachable!()
                };
                Ok((($convert)(n), end))
            }
        }
    };
}

scalar!(bool, "bool", v_Flag, v_Flag, |v| v);
scalar!(String, "text", v_String, v_String, |v| v, snapshots::string);
scalar!(f32, "f32", v_Single, v_Real, |v: f64| v as f32);
scalar!(f64, "f64", v_Real, v_Real, |v| v);

impl Pack for PathBuf {
    fn pack(&self) -> Written {
        Ok(Item::v_String(
            self.to_str()
                .ok_or("path contains invalid UTF-8 characters")?
                .to_owned(),
        ))
    }

    #[cfg(feature = "full")]
    fn write(&self, out: &mut dyn Write) -> Result<(), String> {
        snapshots::string(
            out,
            self.to_str()
                .ok_or("path contains invalid UTF-8 characters")?,
        )
    }
}

impl Unpack for PathBuf {
    fn unpack(input: Reader) -> Decoded<Self> {
        let (value, end) = input.atom("path string")?;
        let Node::v_String(s) = value.p_node else {
            unreachable!()
        };
        Ok((s.into(), end))
    }
}

impl Pack for () {
    fn pack(&self) -> Written {
        Ok(Item::v_Unit)
    }
}

impl Unpack for () {
    fn unpack(input: Reader) -> Decoded<Self> {
        Ok(((), input.atom("null")?.1))
    }
}

impl<T: Pack> Pack for Option<T> {
    fn pack(&self) -> Written {
        match self {
            Some(value) => value.pack(),
            None => Ok(Item::v_Absent),
        }
    }

    #[cfg(feature = "full")]
    fn write(&self, out: &mut dyn Write) -> Result<(), String> {
        match self {
            Some(value) => value.write(out),
            None => ().write(out),
        }
    }
}

impl<T: Unpack> Unpack for Option<T> {
    fn unpack(input: Reader) -> Decoded<Self> {
        if rv::rv__bind_null(input.0.clone()) {
            return Ok((None, input.atom("null")?.1));
        }
        let (value, end) = T::unpack(input)?;
        Ok((Some(value), end))
    }

    fn absent() -> Option<Self> {
        Some(None)
    }
}

impl Pack for Value {
    fn pack(&self) -> Written {
        match &self.p_node {
            Node::v_Null => ().pack(),
            Node::v_Flag(v) => v.pack(),
            Node::v_Negative(v) => v.pack(),
            Node::v_Unsigned(v) => v.pack(),
            Node::v_Real(v) => v.pack(),
            Node::v_String(v) => v.pack(),
            Node::v_Array(items) => sequence(items.as_slice().iter()),
            Node::v_Object(fields) => {
                let mut output = Object::default();
                for (name, value) in fields.as_map() {
                    output.field(name, value)?;
                }
                output.finish()
            }
        }
    }

    #[cfg(feature = "full")]
    fn write(&self, out: &mut dyn Write) -> Result<(), String> {
        match &self.p_node {
            Node::v_Array(items) => snapshots::array(out, items.as_slice().iter()),
            Node::v_Object(fields) => {
                let mut group = snapshots::Group::open(out, true)?;
                for (name, item) in fields.as_map() {
                    group.field(name, item)?;
                }
                group.finish()
            }
            Node::v_String(v) => snapshots::string(out, v),
            _ => snapshots::scalar(out, self.pack()?),
        }
    }
}

impl Unpack for Value {
    fn unpack(input: Reader) -> Decoded<Self> {
        let toml = input.1;
        let (value, end) = input.atom("value")?;
        Ok((
            if toml {
                rv::rv__bind_toml_value(value)
            } else {
                value
            },
            end,
        ))
    }
}

include!("record_collections.rs");
