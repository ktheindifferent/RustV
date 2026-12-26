// SPDX-License-Identifier: GPL-3.0-only
//! Record the RustV-visible input snapshot. Replays replace only device input.
// The regular update, drawing, audio and callback error paths stay in charge.
use super::gamepad::Gamepad;
use super::replay_format::{self, Contact, List, Pad, Step, Tape, BUTTONS, KEY_NAMES};
#[cfg(not(target_arch = "wasm32"))]
use super::replay_format::{BYTE_LIMIT, TICK_LIMIT};
use super::{rv_Input, rv_Window, KEYS};
#[cfg(not(target_arch = "wasm32"))]
use std::{
    fs::{File, OpenOptions},
    io::{Read, Write},
    path::PathBuf,
};

/// Mouse and window states carried across compressed replay frames and live web updates.
#[derive(Default)]
pub(super) struct Previous {
    left: bool,
    right: bool,
    unfocused: bool,
}

pub(super) enum Stream {
    Live,
    Play {
        tape: Tape,
        length: u64,
        row: usize,
        offset: u64,
        dt: f32,
        previous: Previous,
    },
    #[cfg(not(target_arch = "wasm32"))]
    Record {
        path: PathBuf,
        bytes: Vec<u8>,
        full: bool,
    },
}

fn names(bits: u128, available: &[&str]) -> List<String> {
    List::new(available
        .iter()
        .enumerate()
        .filter(|(i, _)| bits & (1 << i) != 0)
        .map(|(_, name)| (*name).to_owned())
        .collect())
}

fn mask(names: &List<String>, available: &[&str]) -> u128 {
    names.as_slice()
        .iter()
        .filter_map(|name| available.iter().position(|&s| s == name))
        .fold(0, |bits, i| bits | (1 << i))
}

pub(super) fn capture(input: &rv_Input) -> Step {
    let pad = input.pad;
    Step {
        p_dt: Some(input.p_dt),
        p_keys: names(input.down, KEY_NAMES),
        p_pressed: names(input.pressed, KEY_NAMES),
        p_repeated: names(input.repeated, KEY_NAMES),
        p_released: names(input.released, KEY_NAMES),
        p_x: input.p_mouse_x,
        p_y: input.p_mouse_y,
        p_dx: input.p_mouse_dx,
        p_dy: input.p_mouse_dy,
        p_wheel: input.p_wheel,
        p_left: input.p_left,
        p_left_pressed: input.p_left_pressed,
        p_left_released: input.p_left_released,
        p_right: input.p_right,
        p_right_pressed: input.p_right_pressed,
        p_right_released: input.p_right_released,
        p_clicked: input.p_clicked,
        p_clicked_at: (input.p_clicked
            && (input.p_click_x != input.p_mouse_x || input.p_click_y != input.p_mouse_y))
            .then_some((input.p_click_x, input.p_click_y)),
        p_focused: (!input.p_focused).then_some(false),
        p_focus_lost: input.p_focus_lost,
        p_focus_gained: input.p_focus_gained,
        p_contacts: List::new(input.contacts.iter().map(Contact::sample).collect()),
        p_payload: input.p_text.clone(),
        p_pad: input.p_gamepad.then(|| Pad {
            p_axes: List::new(pad.axes.to_vec()),
            p_buttons: names(pad.down.into(), &BUTTONS),
            p_pressed: names(pad.pressed.into(), &BUTTONS),
            p_released: names(pad.released.into(), &BUTTONS),
        }),
        p_ticks: None,
    }
}

// Live WebAssembly input and recordings use identical transition rules.
pub(super) fn apply_step(
    event: &mut rv_Input,
    step: &Step,
    first: bool,
    default_dt: f32,
    keys: u128,
    buttons: u32,
    previous: &mut Previous,
) {
    event.p_dt = step.p_dt.unwrap_or(default_dt);
    event.down = mask(&step.p_keys, KEY_NAMES);
    event.pressed = event.down & !keys;
    event.repeated = if first { mask(&step.p_repeated, KEY_NAMES) } else { 0 };
    event.released = keys & !event.down;
    if first {
        event.pressed |= mask(&step.p_pressed, KEY_NAMES);
        event.released |= mask(&step.p_released, KEY_NAMES) | (event.pressed & !event.down);
    }
    event.p_mouse_x = step.p_x;
    event.p_mouse_y = step.p_y;
    event.p_mouse_dx = if first { step.p_dx } else { 0.0 };
    event.p_mouse_dy = if first { step.p_dy } else { 0.0 };
    event.p_wheel = if first { step.p_wheel } else { 0.0 };
    event.p_text.clear();
    if first {
        event.p_text.push_str(&step.p_payload);
    }
    event.p_left = step.p_left;
    event.p_right = step.p_right;
    event.p_left_pressed = step.p_left && !previous.left || first && step.p_left_pressed;
    event.p_left_released = !step.p_left && previous.left || first && step.p_left_released;
    event.p_right_pressed = step.p_right && !previous.right || first && step.p_right_pressed;
    event.p_right_released = !step.p_right && previous.right || first && step.p_right_released;
    event.p_focused = step.p_focused.unwrap_or(true);
    event.p_focus_lost = !event.p_focused && !previous.unfocused || first && step.p_focus_lost;
    event.p_focus_gained = event.p_focused && previous.unfocused || first && step.p_focus_gained;
    event.p_clicked = first && step.p_clicked;
    (event.p_click_x, event.p_click_y) = step
        .p_clicked_at
        .filter(|_| event.p_clicked)
        .unwrap_or((step.p_x, step.p_y));
    event.contacts = step.p_contacts.as_slice().iter().cloned().map(Contact::from)
        .filter_map(|point| if first { Some(point) } else { point.held() })
        .collect();
    previous.left = step.p_left;
    previous.right = step.p_right;
    previous.unfocused = !event.p_focused;
    event.p_gamepad = step.p_pad.is_some();
    let mut pad = Gamepad::default();
    if let Some(raw) = &step.p_pad {
        pad.axes[..raw.p_axes.as_slice().len()].copy_from_slice(raw.p_axes.as_slice());
        pad.down = mask(&raw.p_buttons, &BUTTONS) as u32;
        if first {
            pad.pressed = mask(&raw.p_pressed, &BUTTONS) as u32;
            pad.released = mask(&raw.p_released, &BUTTONS) as u32;
        }
    }
    event.pad = pad.finish(buttons);
}

impl Stream {
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn open(window: &rv_Window) -> Result<Self, String> {
        let play = std::env::var_os("RUSTV_LANTERN_REPLAY");
        let record = std::env::var_os("RUSTV_LANTERN_RECORD");
        let (w, h) = (window.p_width, window.p_height);
        if play.is_some() && record.is_some() {
            return Err("cannot record live input during replay".into());
        }
        if let Some(path) = play {
            let mut source = Vec::new();
            File::open(&path)
                .and_then(|f| f.take((BYTE_LIMIT + 1) as u64).read_to_end(&mut source))
                .map_err(|e| format!("cannot read replay {path:?}. {e}"))?;
            return Self::play(&source, window);
        }
        if let Some(path) = record {
            let bytes =
                format!(r#"{{"version":1,"width":{w},"height":{h},"frames":["#).into_bytes();
            return Ok(Self::Record {
                path: path.into(),
                bytes,
                full: false,
            });
        }
        Ok(Self::Live)
    }

    pub(super) fn play(source: &[u8], window: &rv_Window) -> Result<Self, String> {
        let (tape, length) = replay_format::read(source, window.p_width, window.p_height)?;
        if KEYS.len() < KEY_NAMES.len()
            && tape.p_frames.as_slice().iter().any(|step| {
                step.p_keys.as_slice()
                    .iter()
                    .chain(step.p_pressed.as_slice())
                    .chain(step.p_repeated.as_slice())
                    .chain(step.p_released.as_slice())
                    .any(|key| key == "F6")
            })
        {
            return Err("this LanternEngine revision cannot replay F6".into());
        }
        Ok(Self::Play {
            tape,
            length,
            row: 0,
            offset: 0,
            dt: 1.0 / window.p_fps as f32,
            previous: Previous::default(),
        })
    }

    pub(super) fn length(&self) -> Option<u64> {
        if let Self::Play { length, .. } = self {
            Some(*length)
        } else {
            None
        }
    }

    pub(super) fn tick(
        &mut self,
        event: &mut rv_Input,
        keys: u128,
        buttons: u32,
    ) -> Result<(), String> {
        match self {
            Self::Live => {}
            #[cfg(not(target_arch = "wasm32"))]
            Self::Record { bytes, full, .. } => {
                if *full {
                    return Ok(());
                }
                let raw = replay_format::encode(capture(event))?;
                if bytes.len() + raw.len() + 5 > BYTE_LIMIT || event.p_frame >= TICK_LIMIT {
                    *full = true;
                    eprintln!("Lantern recording limit reached after {} frames. Saving the recorded portion.", event.p_frame);
                    return Ok(());
                }
                if event.p_frame != 0 {
                    bytes.push(b',');
                }
                bytes.push(b'\n');
                bytes.extend_from_slice(raw.as_bytes());
            }
            Self::Play {
                tape,
                row,
                offset,
                dt,
                previous,
                ..
            } => {
                let step = tape.p_frames.as_slice().get(*row).ok_or("replay has ended")?;
                let first = *offset == 0;
                apply_step(event, step, first, *dt, keys, buttons, previous);
                *offset += 1;
                if *offset == step.p_ticks.unwrap_or(1) {
                    *offset = 0;
                    *row += 1;
                }
            }
        }
        Ok(())
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn finish(self) -> Result<(), String> {
        if let Self::Record {
            path, mut bytes, ..
        } = self
        {
            if bytes.last() == Some(&b'[') {
                return Err("no input frames were recorded".into());
            }
            bytes.extend_from_slice(b"]}\n");
            let mut output = OpenOptions::new();
            output.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                output.mode(0o600);
            }
            output
                .open(&path)
                .and_then(|mut f| f.write_all(&bytes))
                .map_err(|e| format!("cannot write recording {path:?}. {e}"))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recording_uses_the_engine_key_order() {
        let names: Vec<_> = KEYS.iter().map(|&(name, _)| name).collect();
        assert_eq!(names, KEY_NAMES[..names.len()]);
        assert!(names.len() >= KEY_NAMES.len() - 1);
    }
}
