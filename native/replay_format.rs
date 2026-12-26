// SPDX-License-Identifier: GPL-3.0-only
//! Portable Lantern input. Both the native game loop and the browser worker
//! check this schema. A row specifies a complete input state for one or more
//! ticks. One-shot input belongs to the first tick in the row.
#[cfg(target_arch = "wasm32")]
use crate as rustv_modules;
use serde::{Deserialize, Serialize};

pub const BYTE_LIMIT: usize = 2 * 1024 * 1024;
pub const TICK_LIMIT: u64 = 36000;

pub const BUTTONS: [&str; 32] = [
    "South",
    "East",
    "West",
    "North",
    "Back",
    "Guide",
    "Start",
    "LeftStick",
    "RightStick",
    "LeftShoulder",
    "RightShoulder",
    "DpadUp",
    "DpadDown",
    "DpadLeft",
    "DpadRight",
    "Misc1",
    "RightPaddle1",
    "LeftPaddle1",
    "RightPaddle2",
    "LeftPaddle2",
    "Touchpad",
    "Misc2",
    "Misc3",
    "Misc4",
    "Misc5",
    "Misc6",
    "LeftTrigger",
    "RightTrigger",
    "LeftStickUp",
    "LeftStickDown",
    "LeftStickLeft",
    "LeftStickRight",
];
pub const KEY_NAMES: &[&str] = &[
    "A",
    "B",
    "C",
    "D",
    "E",
    "F",
    "G",
    "H",
    "I",
    "J",
    "K",
    "L",
    "M",
    "N",
    "O",
    "P",
    "Q",
    "R",
    "S",
    "T",
    "U",
    "V",
    "W",
    "X",
    "Y",
    "Z",
    "Left",
    "Right",
    "Up",
    "Down",
    "Escape",
    "Space",
    "Return",
    "Backspace",
    "Tab",
    "LeftCtrl",
    "LeftShift",
    "LeftAlt",
    "LeftGui",
    "RightCtrl",
    "RightShift",
    "RightAlt",
    "RightGui",
    "Delete",
    "Home",
    "End",
    "PageUp",
    "PageDown",
    "Minus",
    "Equals",
    "Period",
    "Slash",
    "LeftBracket",
    "RightBracket",
    "Backslash",
    "Semicolon",
    "Apostrophe",
    "Comma",
    "F11",
    "Num0",
    "Num1",
    "Num2",
    "Num3",
    "Num4",
    "Num5",
    "Num6",
    "Num7",
    "Num8",
    "Num9",
    "F6",
];

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tape {
    pub version: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<u64>,
    #[serde(deserialize_with = "read_frames")]
    pub frames: Vec<Step>,
}

fn read_frames<'de, D: serde::Deserializer<'de>>(input: D) -> Result<Vec<Step>, D::Error> {
    struct Entries;
    impl<'de> serde::de::Visitor<'de> for Entries {
        type Value = Vec<Step>;
        fn expecting(&self, out: &mut std::fmt::Formatter) -> std::fmt::Result {
            out.write_str("a list of Lantern inputs")
        }
        fn visit_seq<A: serde::de::SeqAccess<'de>>(
            self,
            mut items: A,
        ) -> Result<Self::Value, A::Error> {
            let mut steps = Vec::new();
            while let Some(step) = items.next_element()? {
                if steps.len() == TICK_LIMIT as usize {
                    return Err(serde::de::Error::custom("too many replay entries"));
                }
                steps.push(step);
            }
            Ok(steps)
        }
    }
    input.deserialize_seq(Entries)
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

impl Contact {
    pub fn held(&self) -> Option<Self> {
        (!self.released).then_some(Self {
            pressed: false,
            dx: 0.0,
            dy: 0.0,
            ..*self
        })
    }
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

// The JSON runtime owns parsing and validation. Convert the generated
// records here to retain the engine field names and recording format.
use rustv_modules::json::replay::{self as input, List};

fn input_names() -> (List<String>, List<String>) {
    static NAMES: std::sync::OnceLock<(List<String>, List<String>)> = std::sync::OnceLock::new();
    NAMES.get_or_init(|| {
        let names = |values: &[&str]| List::new(values.iter().map(|s| (*s).to_owned()).collect());
        (names(KEY_NAMES), names(&BUTTONS))
    }).clone()
}

impl From<input::Pad> for Pad {
    fn from(row: input::Pad) -> Self {
        Self {
            axes: row.p_axes.into_vec(),
            buttons: row.p_buttons.into_vec(),
            pressed: row.p_pressed.into_vec(),
            released: row.p_released.into_vec(),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Pad {
    fn sample(&self) -> input::Pad {
        input::Pad {
            p_axes: List::new(self.axes.clone()),
            p_buttons: List::new(self.buttons.clone()),
            p_pressed: List::new(self.pressed.clone()),
            p_released: List::new(self.released.clone()),
        }
    }
}

impl From<input::Contact> for Contact {
    fn from(row: input::Contact) -> Self {
        Self {
            id: row.p_id as u32,
            kind: if row.p_pen { Source::Pen } else { Source::Touch },
            x: row.p_x,
            y: row.p_y,
            dx: row.p_dx,
            dy: row.p_dy,
            pressure: row.p_pressure,
            tilt_x: row.p_tilt_x,
            tilt_y: row.p_tilt_y,
            eraser: row.p_eraser,
            barrel: row.p_barrel,
            pressed: row.p_pressed,
            released: row.p_released,
            canceled: row.p_canceled,
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Contact {
    fn sample(&self) -> input::Contact {
        input::Contact {
            p_id: self.id.into(),
            p_pen: self.kind == Source::Pen,
            p_x: self.x,
            p_y: self.y,
            p_dx: self.dx,
            p_dy: self.dy,
            p_pressure: self.pressure,
            p_tilt_x: self.tilt_x,
            p_tilt_y: self.tilt_y,
            p_eraser: self.eraser,
            p_barrel: self.barrel,
            p_pressed: self.pressed,
            p_released: self.released,
            p_canceled: self.canceled,
        }
    }
}

impl From<input::Step> for Step {
    fn from(row: input::Step) -> Self {
        Self {
            ticks: row.p_ticks,
            dt: row.p_dt,
            keys: row.p_keys.into_vec(),
            repeated: row.p_repeated.into_vec(),
            pressed: row.p_pressed.into_vec(),
            released: row.p_released.into_vec(),
            text: row.p_payload,
            x: row.p_x,
            y: row.p_y,
            dx: row.p_dx,
            dy: row.p_dy,
            wheel: row.p_wheel,
            left: row.p_left,
            right: row.p_right,
            left_pressed: row.p_left_pressed,
            right_pressed: row.p_right_pressed,
            left_released: row.p_left_released,
            right_released: row.p_right_released,
            clicked: row.p_clicked,
            clicked_at: row.p_clicked_at.map(|(x, y)| [x, y]),
            focused: row.p_focused,
            focus_lost: row.p_focus_lost,
            focus_gained: row.p_focus_gained,
            contacts: row.p_contacts.into_vec().into_iter().map(Contact::from).collect(),
            pad: row.p_pad.map(Pad::from),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Step {
    fn sample(&self) -> input::Step {
        input::Step {
            p_ticks: self.ticks,
            p_dt: self.dt,
            p_keys: List::new(self.keys.clone()),
            p_repeated: List::new(self.repeated.clone()),
            p_pressed: List::new(self.pressed.clone()),
            p_released: List::new(self.released.clone()),
            p_payload: self.text.clone(),
            p_x: self.x,
            p_y: self.y,
            p_dx: self.dx,
            p_dy: self.dy,
            p_wheel: self.wheel,
            p_left: self.left,
            p_right: self.right,
            p_left_pressed: self.left_pressed,
            p_right_pressed: self.right_pressed,
            p_left_released: self.left_released,
            p_right_released: self.right_released,
            p_clicked: self.clicked,
            p_clicked_at: self.clicked_at.map(|[x, y]| (x, y)),
            p_focused: self.focused,
            p_focus_lost: self.focus_lost,
            p_focus_gained: self.focus_gained,
            p_contacts: List::new(self.contacts.iter().map(Contact::sample).collect()),
            p_pad: self.pad.as_ref().map(Pad::sample),
        }
    }

    pub fn check(&self) -> Result<(), String> {
        let (keys, buttons) = input_names();
        input::check(self.sample(), keys, buttons)
    }
}

impl From<input::Tape> for Tape {
    fn from(row: input::Tape) -> Self {
        Self {
            version: row.p_version as u32,
            width: row.p_width,
            height: row.p_height,
            frames: row.p_frames.into_vec().into_iter().map(Step::from).collect(),
        }
    }
}

impl Tape {
    pub fn read(source: &[u8], width: u64, height: u64) -> Result<(Self, u64), String> {
        if source.len() > BYTE_LIMIT {
            return Err("replay exceeds 2 MiB".into());
        }
        let (keys, buttons) = input_names();
        let (tape, length) = input::read(source.into(), width, height, keys, buttons)?;
        Ok((Self::from(tape), length))
    }
}
