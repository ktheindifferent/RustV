// SPDX-License-Identifier: GPL-3.0-only
//! File and allocation boundaries for RustV-SDL's slice-based WAVE codec.
use super::{
    policy::{
        self as port,
        native::{Buffer, View},
    },
    AUDIO_MIB,
};

fn message(code: u64) -> String {
    port::rv__wave_error(code)
}

pub fn check_size(size: u64) -> Result<(), String> {
    port::rv__audio_limit(size, AUDIO_MIB)
}

// Return stereo f32 bytes at the original rate. The game mixer advances
// through a clip in source frames, even when the output device differs.
pub fn stereo(file: &[u8], max_stereo: usize) -> Result<(u32, Vec<u8>), String> {
    if file.len() > 32 * 1024 * 1024 {
        return Err("Lantern sound expects at most 32 MiB of WAV data".into());
    }
    let info = port::rv_sdl_wave_clip(View::Read(file));
    if info.p_error != 0 {
        return Err(message(info.p_error));
    }
    if info.p_frames > (max_stereo / 8) as u64 {
        return Err("Decoded WAVE clip exceeds the available sound storage".into());
    }
    let mut stereo = vec![0; info.p_frames as usize * 8];
    let code = port::rv_sdl_wave_stereo(Buffer::new(&mut stereo), View::Read(file));
    if code != 0 {
        return Err(message(code));
    }
    Ok((info.p_rate as u32, stereo))
}
