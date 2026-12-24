// SPDX-License-Identifier: GPL-3.0-only
//! Source ownership and worker dispatch for std syntax.
#![allow(
    dead_code,
    unused_parens,
    unused_braces,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals
)]
use crate as rustv_modules;
use rustv_std::prelude::*;

include!(concat!(env!("RUSTV_CORE_DIR"), "/syntax_tree.rs"));
pub type Tree = rv_Tree;
pub type Node = rv_Node;

#[allow(dead_code, unused_imports, unused_variables)]
mod engine {
    include!(concat!(env!("RUSTV_CORE_DIR"), "/syntax_machine.rs"));
}

mod host {
    use super::{rv__Language as Language, rv__Span as Span};
    use crate::text::View;
    use rustv_std::{prelude::TaskFuture, worker, RvList};

    // Materialize only names present in this input. ERROR has the reserved
    // node kind u16::MAX, outside the grammar's ordinary symbol table.
    struct Names {
        slots: Vec<Option<u64>>,
        used: Vec<String>,
    }
    impl Names {
        fn new(count: usize) -> Self {
            Self {
                slots: vec![None; count + 1],
                used: Vec::new(),
            }
        }
        fn index(&mut self, id: u16, name: impl FnOnce() -> &'static str) -> u64 {
            let slot = usize::from(id).min(self.slots.len() - 1);
            *self.slots[slot].get_or_insert_with(|| {
                let index = self.used.len() as u64;
                self.used.push(name().to_owned());
                index
            })
        }
    }
    type Events = (RvList<Span>, RvList<u64>, RvList<String>, RvList<String>);

    fn parsed(data: std::sync::Arc<[u8]>, source: &str) -> Result<Events, String> {
        let (hits, kinds, fields) =
            super::engine::rv__scan(data, source.as_bytes().into(), source.len() as u64)
                .ok_or("syntax parser stopped")?;
        let count = hits.as_slice().len();
        let mut spans = Vec::with_capacity(count);
        let mut depths = Vec::with_capacity(count);
        for hit in hits.as_slice() {
            spans.push(Span {
                p_kind: hit.p_kind,
                p_field: hit.p_field,
                p_start: hit.p_start.p_at,
                p_end: hit.p_end.p_at,
                p_first_row: hit.p_start.p_row,
                p_last_row: hit.p_end.p_row,
            });
            depths.push(hit.p_depth);
        }
        Ok((
            RvList::new(spans),
            RvList::new(depths),
            RvList::new(kinds.into_vec()),
            RvList::new(fields.into_vec()),
        ))
    }

    pub(super) fn rv_scan(language: Language, source: View) -> TaskFuture<Result<Events, String>> {
        Box::pin(worker(move || {
            let grammar: tree_sitter::Language = match language {
                Language::v_C => return parsed(super::engine::rv__c(), source.as_str()),
                Language::v_Cpp => return parsed(super::engine::rv__cpp_table(), source.as_str()),
                Language::v_Go => return parsed(super::engine::rv__go(), source.as_str()),
                Language::v_Java => return parsed(super::engine::rv__java(), source.as_str()),
                Language::v_Javascript => {
                    return parsed(super::engine::rv__javascript(), source.as_str())
                }
                Language::v_Python => tree_sitter_python::LANGUAGE.into(),
                Language::v_Rust => {
                    return parsed(super::engine::rv__rust_table(), source.as_str())
                }
                Language::v_Typescript => {
                    return parsed(super::engine::rv__typescript(), source.as_str())
                }
                Language::v_Tsx => return parsed(super::engine::rv__tsx(), source.as_str()),
            };
            let mut parser = tree_sitter::Parser::new();
            parser.set_language(&grammar).map_err(|e| e.to_string())?;
            let parsed = parser
                .parse(source.as_str(), None)
                .ok_or("syntax parser stopped")?;
            let mut kinds = Names::new(grammar.node_kind_count());
            let mut fields = Names::new(grammar.field_count());
            let mut spans = Vec::new();
            let mut depths = Vec::new();
            let mut depth = 0;
            let mut cursor = parsed.walk();
            'walk: loop {
                let node = cursor.node();
                if node.is_named() {
                    let field = cursor.field_id().map_or(0, |field| {
                        1 + fields.index(field.get(), || {
                            grammar.field_name_for_id(field.get()).unwrap_or("")
                        })
                    });
                    spans.push(Span {
                        p_kind: kinds.index(node.kind_id(), || node.kind()),
                        p_field: field,
                        p_start: node.start_byte() as u64,
                        p_end: node.end_byte() as u64,
                        p_first_row: node.start_position().row as u64,
                        p_last_row: node.end_position().row as u64,
                    });
                    depths.push(depth);
                }
                if cursor.goto_first_child() {
                    depth += u64::from(node.is_named());
                    continue;
                }
                loop {
                    if cursor.goto_next_sibling() {
                        break;
                    }
                    if !cursor.goto_parent() {
                        break 'walk;
                    }
                    depth -= u64::from(cursor.node().is_named());
                }
            }
            Ok((
                RvList::new(spans),
                RvList::new(depths),
                RvList::new(kinds.used),
                RvList::new(fields.used),
            ))
        }))
    }
}
