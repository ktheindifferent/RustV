// SPDX-License-Identifier: GPL-3.0-only
//! Translate validated rows directly to the worker's sparse response.
//! Keep one row per hold. The interpreter advances the tick cursor.
use super::wire::{Output, Wire};
use crate::json_scan::rustv::{self as input, RvList};
use crate::replay_keys::{BUTTONS, KEY_NAMES};

pub(super) fn read(bytes: &[u8], width: u32, height: u32) -> Result<(input::rv__InputTape, u64), String> {
    if bytes.len() > 2 * 1024 * 1024 {
        return Err("replay exceeds 2 MiB".into());
    }
    let names = |items: &[&str]| RvList::new(items.iter().map(|s| (*s).to_owned()).collect());
    input::rv__input_replay(bytes.into(), width.into(), height.into(), names(KEY_NAMES), names(&BUTTONS))
}

impl<T: Wire> Wire for RvList<T> {
    fn send(&self, out: &mut Output<'_>) -> Result<(), ()> {
        self.as_slice().send(out)
    }
}

impl Output<'_> {
    fn optional<T: Wire>(&mut self, name: &str, value: &Option<T>) -> Result<(), ()> {
        if let Some(value) = value {
            self.field(name, value)?;
        }
        Ok(())
    }

    fn items<T: Wire>(&mut self, name: &str, values: &RvList<T>) -> Result<(), ()> {
        if !values.as_slice().is_empty() {
            self.field(name, values)?;
        }
        Ok(())
    }

    fn active<T: Wire + Default + PartialEq>(&mut self, name: &str, value: &T) -> Result<(), ()> {
        if *value != T::default() {
            self.field(name, value)?;
        }
        Ok(())
    }
}

impl Wire for input::rv__InputPad {
    fn send(&self, out: &mut Output<'_>) -> Result<(), ()> {
        out.object(|row| {
            row.items("axes", &self.p_axes)?;
            row.items("buttons", &self.p_buttons)?;
            row.items("pressed", &self.p_pressed)?;
            row.items("released", &self.p_released)?;
            Ok(())
        })
    }
}

impl Wire for input::rv__InputContact {
    fn send(&self, out: &mut Output<'_>) -> Result<(), ()> {
        out.object(|row| {
            row.field("id", &self.p_id)?;
            row.field("kind", if self.p_pen { "pen" } else { "touch" })?;
            row.field("x", &self.p_x)?;
            row.field("y", &self.p_y)?;
            row.active("dx", &self.p_dx)?;
            row.active("dy", &self.p_dy)?;
            row.active("pressure", &self.p_pressure)?;
            row.active("tiltX", &self.p_tilt_x)?;
            row.active("tiltY", &self.p_tilt_y)?;
            row.active("eraser", &self.p_eraser)?;
            row.active("barrel", &self.p_barrel)?;
            row.active("pressed", &self.p_pressed)?;
            row.active("released", &self.p_released)?;
            row.active("canceled", &self.p_canceled)?;
            Ok(())
        })
    }
}

impl Wire for input::rv__InputStep {
    fn send(&self, out: &mut Output<'_>) -> Result<(), ()> {
        out.object(|row| {
            row.optional("ticks", &self.p_ticks)?;
            row.optional("dt", &self.p_dt)?;
            row.items("keys", &self.p_keys)?;
            row.items("repeated", &self.p_repeated)?;
            row.items("pressed", &self.p_pressed)?;
            row.items("released", &self.p_released)?;
            row.active("text", &self.p_payload)?;
            row.active("x", &self.p_x)?;
            row.active("y", &self.p_y)?;
            row.active("dx", &self.p_dx)?;
            row.active("dy", &self.p_dy)?;
            row.active("wheel", &self.p_wheel)?;
            row.active("left", &self.p_left)?;
            row.active("right", &self.p_right)?;
            row.active("leftPressed", &self.p_left_pressed)?;
            row.active("rightPressed", &self.p_right_pressed)?;
            row.active("leftReleased", &self.p_left_released)?;
            row.active("rightReleased", &self.p_right_released)?;
            row.active("clicked", &self.p_clicked)?;
            row.optional("clickedAt", &self.p_clicked_at)?;
            row.optional("focused", &self.p_focused)?;
            row.active("focusLost", &self.p_focus_lost)?;
            row.active("focusGained", &self.p_focus_gained)?;
            row.items("contacts", &self.p_contacts)?;
            row.optional("pad", &self.p_pad)?;
            Ok(())
        })
    }
}

impl Wire for input::rv__InputTape {
    fn send(&self, out: &mut Output<'_>) -> Result<(), ()> {
        out.object(|row| {
            row.field("version", &self.p_version)?;
            row.optional("width", &self.p_width)?;
            row.optional("height", &self.p_height)?;
            row.field("frames", &self.p_frames)?;
            Ok(())
        })
    }
}
