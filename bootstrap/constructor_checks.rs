// SPDX-License-Identifier: GPL-3.0-only
//! Lend collected declarations to the synchronous RustV diagnostics.
//! Keep the seed's BTree traversal order without copying entire scopes.
use super::super::{scanner::*, spelling, Result};
use super::{Fields, Supplied};
use std::collections::{BTreeMap, BTreeSet};

fn check(issue: String) -> Result<()> {
    if issue.is_empty() {
        Ok(())
    } else {
        Err(issue)
    }
}

pub(in super::super) fn arguments(count: usize) -> String {
    rv_argument_label(count as u64)
}

pub(super) fn count(label: &str, expected: usize, actual: usize) -> Result<()> {
    check(rv_argument_issue(expected as u64, actual as u64, false, || {
        label.to_owned()
    }))
}

pub(super) fn callback(name: &str, expected: usize, actual: usize) -> Result<()> {
    check(rv_argument_issue(expected as u64, actual as u64, true, || {
        name.to_owned()
    }))
}

fn payload<T>(fields: &Fields<T>) -> rv_Payload {
    match fields {
        Fields::Unit => rv_Payload::v_Unit,
        Fields::Positional(n) => rv_Payload::v_Positional(*n as u64),
        Fields::Named(_) => rv_Payload::v_Named,
    }
}

impl Fields {
    pub(super) fn check(&self, label: &str, supplied: Supplied, rest: bool, at: &mut usize) -> Result<()> {
        if let (Fields::Named(expected), Fields::Named(actual)) = (self, &supplied) {
            return named(label, expected, actual, rest, at);
        }
        check(rv_payload_issue(
            label.to_owned(),
            payload(self),
            payload(&supplied),
        ))
    }
}

pub(super) fn named(
    label: &str,
    expected: &BTreeSet<String>,
    actual: &BTreeMap<String, usize>,
    rest: bool,
    at: &mut usize,
) -> Result<()> {
    let mut supplied = actual.iter();
    let mut required = expected.iter();
    let issue = rv_check_fields(
        actual.len() as u64,
        expected.len() as u64,
        rest,
        |_| {
            let (name, &site) = supplied.next().unwrap();
            (!expected.contains(name)).then_some(site as u64)
        },
        |_| !actual.contains_key(required.next().unwrap()),
    );
    match issue {
        rv_FieldIssue::v_Valid => Ok(()),
        rv_FieldIssue::v_Extra(i, site) => {
            *at = site as usize;
            let name = actual.keys().nth(i as usize).unwrap();
            let choices = expected.iter().filter(|key| !actual.contains_key(*key));
            let hint = spelling::closest(name, choices.map(String::as_str));
            Err(rv_field_issue(
                label.to_owned(),
                name.clone(),
                false,
                hint.map(str::to_owned),
            ))
        }
        rv_FieldIssue::v_Missing(i) => {
            let name = expected.iter().nth(i as usize).unwrap();
            Err(rv_field_issue(label.to_owned(), name.clone(), true, None))
        }
    }
}

pub(super) fn exhaustive(
    name: &str,
    variants: &BTreeMap<String, Fields>,
    covered: &BTreeSet<String>,
) -> Result<()> {
    let mut keys = variants.keys();
    check(rv_uncovered_variant(
        name.to_owned(),
        variants.len() as u64,
        |_| {
            let variant = keys.next().unwrap();
            (!covered.contains(variant)).then(|| variant.clone())
        },
    ))
}
