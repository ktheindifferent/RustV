// SPDX-License-Identifier: GPL-3.0-only
//! Internal bridge between the SDK scanner and the Lantern input loop.
pub use crate::json_scan::rustv::{
    rv__InputContact as Contact, rv__InputPad as Pad, rv__InputStep as Step,
    rv__InputTape as Tape, rv__frame_record as record, rv__input_live as live,
    rv__input_empty as empty, rv__input_replay as read,
    RvList as List,
};
