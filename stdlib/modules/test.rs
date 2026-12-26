// SPDX-License-Identifier: GPL-3.0-only
//! Small assertions shared by application tests and standalone examples.
#[allow(unused_parens, unused_braces, non_camel_case_types, non_snake_case)]
mod cases {
    use crate as rustv_modules;
    use rustv_std::prelude::*;
    include!(concat!(env!("RUSTV_CORE_DIR"), "/test.rs"));
}
pub use cases::*;
pub type Counterexample<T> = rv_Counterexample<T>;

use std::any::Any;
use std::path::{Component, PathBuf};
use std::sync::Arc;

include!(concat!(env!("RUSTV_CORE_DIR"), "/test_checks.rs"));

mod host {
    use super::*;

    pub(super) fn rv_normal(name: PathBuf) -> bool {
        name.components().all(|p| matches!(p, Component::Normal(_)))
    }
    pub(super) fn rv_joined(root: PathBuf, name: PathBuf) -> PathBuf {
        root.join(name)
    }
    pub(super) fn rv_absolute(name: PathBuf) -> Result<PathBuf, String> {
        name.canonicalize().map_err(|e| e.to_string())
    }
    pub(super) fn rv_within(root: PathBuf, name: PathBuf) -> bool {
        name.starts_with(root)
    }
    pub(super) fn rv_regular(name: PathBuf) -> bool {
        name.is_file()
    }
    pub(super) fn rv_read_file(name: PathBuf) -> Result<Arc<[u8]>, String> {
        std::fs::read(name)
            .map(Arc::from)
            .map_err(|e| e.to_string())
    }
    pub(super) fn rv_as_text(data: Arc<[u8]>) -> Result<String, String> {
        std::str::from_utf8(&data)
            .map(str::to_owned)
            .map_err(|e| e.to_string())
    }
}

fn report(failure: Option<String>) {
    if let Some(message) = failure {
        panic!("{message}");
    }
}

pub async fn rv_expect(condition: bool, message: String) {
    report(rustv::rv_expect(condition, message))
}

// RustV collections and equality-enabled records need not implement Debug.
// Include actual scalar values where possible without imposing that bound.
fn display(value: &dyn Any) -> Option<String> {
    macro_rules! scalar {
        ($($t:ty),*) => {
            $(if let Some(v) = value.downcast_ref::<$t>() { return Some(format!("{v:?}")); })*
        }
    }
    scalar!(bool, u64, i64, f32, f64, String);
    None
}

pub async fn rv_equal<T: PartialEq + 'static>(actual: T, expected: T) {
    // Borrow both operands. A diagnostic must never clone the tested value.
    report(rustv::rv_equal(&actual, &expected, || {
        Some((display(&actual)?, display(&expected)?))
    }))
}

pub async fn rv_not_equal<T: PartialEq>(actual: T, other: T) {
    report(rustv::rv_not_equal(&actual, &other))
}

pub async fn rv_close(actual: f32, expected: f32, tolerance: f32) {
    report(rustv::rv_close(actual, expected, tolerance))
}

pub async fn rv_close64(actual: f64, expected: f64, tolerance: f64) {
    report(rustv::rv_close64(actual, expected, tolerance))
}

pub async fn rv_fixture_bytes(name: String) -> Result<Arc<[u8]>, String> {
    rustv_std::worker(move || rustv::rv_fixture_bytes(name)).await
}

pub async fn rv_fixture(name: String) -> Result<String, String> {
    rustv_std::worker(move || rustv::rv_fixture(name)).await
}

fn submit(
    kind: impl Into<String>,
    value: impl Into<String>,
    requested: u64,
) -> Result<Option<u64>, String> {
    rustv_std::test_clock::checkpoint(|elapsed, index, expected, written| {
        rustv::rv__clock_row(
            elapsed,
            index,
            expected,
            written,
            kind.into(),
            value.into(),
            requested,
            |s| format!("{s:?}"),
        )
    })
}

pub(crate) fn selected(branch: &'static str) {
    if let Err(message) = submit("select", branch, 0) {
        panic!("{message}");
    }
}

pub async fn rv_advance(milliseconds: u64) -> Result<(), String> {
    rustv_std::test_clock::advance_with(|step| rustv::rv_advance(milliseconds, submit, step)).await
}

pub async fn rv_event(name: String) -> Result<(), String> {
    rustv::rv_event(name, submit)
}
