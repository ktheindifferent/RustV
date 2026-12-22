// SPDX-License-Identifier: GPL-3.0-only
//! Provide normalized components of the parsed URLs to the scope check.
#![allow(dead_code, non_camel_case_types, non_snake_case, unused_parens, unused_braces)]
use crate as rustv_modules;
use rustv_std::prelude::*;

mod host {
    use super::rv__Scope;
    use crate::url::Value;

    pub(super) async fn rv_scope_parts(base: Value, next: Value) -> rv__Scope {
        rv__Scope {
            p_scheme: base.scheme().into(),
            p_prefix: base.path().into(),
            p_path: next.path().into(),
            p_same_origin: base.origin() == next.origin(),
            p_username: !next.username().is_empty(),
            p_password: next.password().is_some(),
            p_fragment: next.fragment().is_some(),
            p_address: next.into(),
        }
    }
}

include!(concat!(env!("RUSTV_CORE_DIR"), "/url_scope.rs"));
