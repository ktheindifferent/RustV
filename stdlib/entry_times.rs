// SPDX-License-Identifier: GPL-3.0-only
//! Preserve the full native timestamp without converting it to signed nanoseconds.
use super::rustv;
use std::time::{SystemTime, UNIX_EPOCH};

pub(super) fn stamp(time: SystemTime) -> rustv::rv__EntryTime {
    let (before, delta) = match time.duration_since(UNIX_EPOCH) {
        Ok(elapsed) => (false, elapsed),
        Err(error) => (true, error.duration()),
    };
    rustv::rv__EntryTime(before, delta.as_secs(), delta.subsec_nanos().into())
}
