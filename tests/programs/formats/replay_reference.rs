// SPDX-License-Identifier: GPL-3.0-only
//! Version 1 Serde schema retained only for compatibility comparisons.
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tape {
    pub version: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<u64>,
    pub frames: Vec<Step>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Pad {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub axes: Vec<f32>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub buttons: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub pressed: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub released: Vec<String>,
}

fn blank<T: PartialEq + Default>(value: &T) -> bool {
    *value == T::default()
}

#[derive(Default, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    #[default]
    Touch,
    Pen,
}

/// The primary mouse is already present on Step. Each non-mouse contact
/// appears for every tick of its lifetime, including a final release sample.
#[derive(Default, Clone, Copy, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct Contact {
    pub id: u32,
    pub kind: Source,
    pub x: f32,
    pub y: f32,
    #[serde(skip_serializing_if = "blank")]
    pub dx: f32,
    #[serde(skip_serializing_if = "blank")]
    pub dy: f32,
    #[serde(skip_serializing_if = "blank")]
    pub pressure: f32,
    #[serde(skip_serializing_if = "blank")]
    pub tilt_x: f32,
    #[serde(skip_serializing_if = "blank")]
    pub tilt_y: f32,
    #[serde(skip_serializing_if = "blank")]
    pub eraser: bool,
    #[serde(skip_serializing_if = "blank")]
    pub barrel: bool,
    #[serde(skip_serializing_if = "blank")]
    pub pressed: bool,
    #[serde(skip_serializing_if = "blank")]
    pub released: bool,
    #[serde(skip_serializing_if = "blank")]
    pub canceled: bool,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct Step {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticks: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dt: Option<f32>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub keys: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub repeated: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub pressed: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub released: Vec<String>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub text: String,
    #[serde(skip_serializing_if = "blank")]
    pub x: f32,
    #[serde(skip_serializing_if = "blank")]
    pub y: f32,
    #[serde(skip_serializing_if = "blank")]
    pub dx: f32,
    #[serde(skip_serializing_if = "blank")]
    pub dy: f32,
    #[serde(skip_serializing_if = "blank")]
    pub wheel: f32,
    #[serde(skip_serializing_if = "blank")]
    pub left: bool,
    #[serde(skip_serializing_if = "blank")]
    pub right: bool,
    #[serde(skip_serializing_if = "blank")]
    pub left_pressed: bool,
    #[serde(skip_serializing_if = "blank")]
    pub right_pressed: bool,
    #[serde(skip_serializing_if = "blank")]
    pub left_released: bool,
    #[serde(skip_serializing_if = "blank")]
    pub right_released: bool,
    #[serde(skip_serializing_if = "blank")]
    pub clicked: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clicked_at: Option<[f32; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub focused: Option<bool>,
    #[serde(skip_serializing_if = "blank")]
    pub focus_lost: bool,
    #[serde(skip_serializing_if = "blank")]
    pub focus_gained: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub contacts: Vec<Contact>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pad: Option<Pad>,
}
