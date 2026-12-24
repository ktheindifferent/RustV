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
    use super::rv__Span as Span;
    use crate::text::View;
    use rustv_std::{prelude::TaskFuture, worker, RvList};

    type Events = (RvList<Span>, RvList<u64>, RvList<String>, RvList<String>);

    pub(super) fn rv_scan(language: String, source: View) -> TaskFuture<Result<Events, String>> {
        Box::pin(worker(move || {
            let source = source.as_str();
            let (hits, kinds, fields) =
                super::engine::rv__named(language, source.as_bytes().into(), source.len() as u64)?;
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
        }))
    }
}
