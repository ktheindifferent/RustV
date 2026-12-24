// SPDX-License-Identifier: GPL-3.0-only
//! Adapt the declaration parser to the compiler's interned SDK type names.
//! Never enter the function catalog while its signatures are being read.
use super::super::{inference::VIEWS, scanner::*};
use super::{standard, Imports, Shape};

// Only these names can be synthesized by the RustV parser. The remaining
// static strings come from resolved library declarations and view types.
fn atom(name: &str) -> &'static str {
    const NAMES: &[&str] = &[
        "int",
        "i64",
        "i8",
        "u8",
        "i16",
        "u16",
        "i32",
        "u32",
        "f32",
        "f64",
        "bool",
        "unit",
        "text",
        "bytes",
        "path",
        "Mount",
        "Space",
        "image",
        "model",
        "error.Error",
        "json.Value",
        "iter.Iter",
        "iter.Mapper",
        "iter.Reducer",
        "tuple",
        "fn",
        "sdk.Future",
        "array",
        "list",
        "box",
        "set",
        "map",
        "map_key_view",
        "map_value_view",
        "option",
        "result",
    ];
    NAMES
        .iter()
        .copied()
        .find(|&s| s == name)
        .expect("unknown compiler type atom")
}

enum Export {
    View(&'static str, &'static str),
    Record(&'static standard::LibraryType),
    Other,
}

struct Scope {
    words: RvList<String>,
    scope: rv_ShapeScope,
    exports: Vec<Export>,
}

impl Scope {
    fn new(words: &[String], names: &[&str], imports: Option<&Imports>) -> Self {
        let parameters = names.iter().map(|&name| name.to_owned()).collect();
        let mut entries = vec![];
        let mut exports = vec![];
        for (start, path) in words.windows(3).enumerate() {
            if path[1] != "." {
                continue;
            }
            let prefix = path[0].strip_prefix("@#").unwrap_or(&path[0]);
            let owner = match imports {
                Some(map) => match map.get(prefix) {
                    Some(module) => module.as_str(),
                    None => continue,
                },
                None => prefix,
            };
            let member = path[2].as_str();
            let export = if let Some(&(name, item)) = VIEWS
                .iter()
                .find(|(name, _)| name.split_once('.') == Some((owner, member)))
            {
                Export::View(name, item)
            } else if let Some(entry) = standard::library_type(owner, member) {
                Export::Record(entry)
            } else {
                Export::Other
            };
            entries.push(rv_ShapeImport {
                p_start: start as u64,
                p_owner: owner.to_owned(),
                p_view: matches!(export, Export::View(..)),
                p_declared: matches!(export, Export::Record(_)),
            });
            exports.push(export);
        }
        Self {
            words: RvList::new(words.to_vec()),
            scope: rv_ShapeScope {
                p_parameters: RvList::new(parameters),
                p_imports: RvList::new(entries),
                p_catalog: imports.is_none(),
            },
            exports,
        }
    }
}

fn restore(node: rv_TypeShape, exports: &[Export]) -> Shape {
    let children =
        |args: RvList<rv_TypeShape>| args.into_vec().into_iter().map(|a| restore(a, exports)).collect();
    match node {
        rv_TypeShape::v_Opaque => Shape::Opaque,
        rv_TypeShape::v_Infer => Shape::Inferred,
        rv_TypeShape::v_Scalar(name) => Shape::Scalar(atom(&name)),
        rv_TypeShape::v_Length(size) => Shape::Length(size),
        rv_TypeShape::v_Parameter(i) => Shape::Parameter(i as usize),
        rv_TypeShape::v_Associated(i, field) => Shape::Associated(i as usize, field),
        rv_TypeShape::v_Named(name, args) => Shape::Named(name, children(args)),
        rv_TypeShape::v_Composite(name, args) => Shape::Composite(atom(&name), children(args)),
        rv_TypeShape::v_Library(i, defaults, args) => match exports[i as usize] {
            Export::View(name, item) => Shape::Composite(name, vec![Shape::Scalar(item)]),
            Export::Record(entry) => Shape::Composite(
                &entry.name,
                if defaults {
                    entry.defaults.iter().map(|&name| Shape::Scalar(name)).collect()
                } else {
                    children(args)
                },
            ),
            Export::Other => Shape::Opaque,
        },
    }
}

impl Shape {
    pub(super) fn read(words: &[String], names: &[&str], imports: Option<&Imports>) -> Self {
        let input = Scope::new(words, names, imports);
        restore(rv_declaration_shape(input.words, input.scope), &input.exports)
    }
}

pub(super) fn arguments(
    words: &[String],
    names: &[&str],
    imports: &Imports,
) -> (Vec<Shape>, Vec<(String, Shape)>) {
    let input = Scope::new(words, names, Some(imports));
    let parts = rv_trait_shapes(input.words, input.scope);
    let args = parts
        .p_arguments
        .into_vec()
        .into_iter()
        .map(|a| restore(a, &input.exports))
        .collect();
    let bindings = parts
        .p_bindings
        .into_vec()
        .into_iter()
        .map(|a| (a.p_label, restore(a.p_shape, &input.exports)))
        .collect();
    (args, bindings)
}

pub(super) fn constrained_shapes(
    words: &[String],
    names: &[&str],
    imports: &Imports,
    count: usize,
) -> Vec<(usize, Shape)> {
    let input = Scope::new(words, names, Some(imports));
    rv_constrained_shapes(input.words, input.scope, count as u64)
        .into_vec()
        .into_iter()
        .map(|(pos, shape)| (pos as usize, restore(shape, &input.exports)))
        .collect()
}
