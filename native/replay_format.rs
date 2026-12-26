// SPDX-License-Identifier: GPL-3.0-only
//! The RustV scanner owns replay records. Only the device contact type
//! has a distinct representation used by the engine's shared input state.
#[cfg(target_arch = "wasm32")]
use crate as rustv_modules;
pub(super) use rustv_modules::json::replay as input;
pub use input::{List, Step, Tape};
pub type Pad = input::Pad;

pub const BYTE_LIMIT: usize = 2 * 1024 * 1024;
#[cfg(not(target_arch = "wasm32"))]
pub const TICK_LIMIT: u64 = 36000;

include!("replay_keys.rs");

#[derive(Default, Clone, Copy, PartialEq)]
pub enum Source {
    #[default]
    Touch,
    Pen,
}

#[derive(Default, Clone, Copy)]
pub struct Contact {
    pub id: u32,
    pub kind: Source,
    pub x: f32,
    pub y: f32,
    pub dx: f32,
    pub dy: f32,
    pub pressure: f32,
    pub tilt_x: f32,
    pub tilt_y: f32,
    pub eraser: bool,
    pub barrel: bool,
    pub pressed: bool,
    pub released: bool,
    pub canceled: bool,
}

pub(super) fn input_index() -> input::Names {
    static INDEX: std::sync::OnceLock<input::Names> = std::sync::OnceLock::new();
    INDEX.get_or_init(|| {
        let (keys, buttons) = input_names();
        input::index(keys, buttons)
    }).clone()
}

fn input_names() -> (List<String>, List<String>) {
    static NAMES: std::sync::OnceLock<(List<String>, List<String>)> = std::sync::OnceLock::new();
    NAMES.get_or_init(|| {
        let names = |values: &[&str]| List::new(values.iter().map(|s| (*s).to_owned()).collect());
        (names(KEY_NAMES), names(&BUTTONS))
    }).clone()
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

impl Contact {
    pub fn sample(&self) -> input::Contact {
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

#[cfg(target_arch = "wasm32")]
pub fn live(source: &[u8]) -> Result<Step, String> {
    let (keys, buttons) = input_names();
    input::live(source.into(), keys, buttons)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn encode(step: Step) -> Result<String, String> {
    let (keys, buttons) = input_names();
    input::record(step, keys, buttons)
}

pub fn read(source: &[u8], width: u64, height: u64) -> Result<(Tape, u64), String> {
    if source.len() > BYTE_LIMIT {
        return Err("replay exceeds 2 MiB".into());
    }
    let (keys, buttons) = input_names();
    input::read(source.into(), width, height, keys, buttons)
}
