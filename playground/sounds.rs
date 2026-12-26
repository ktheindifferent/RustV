// SPDX-License-Identifier: GPL-3.0-only
//! Keep decoded clips in the program's WebAssembly instance. Only a
//! single update of interleaved samples crosses the worker boundary.
use super::*;
use crate::clips::{self, sound, Clip};

const MAX_CLIPS: usize = 24 * 1024 * 1024;
const RATE: u32 = 44100;

thread_local! {
    static AUDIO: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static WINDOW: std::cell::Cell<(u64, f64)> = const { std::cell::Cell::new((0, 0.0)) };
}

#[no_mangle]
pub extern "C" fn sdk_audio() -> *const u8 {
    AUDIO.with_borrow(|out| out.as_ptr())
}

fn remaining() -> usize {
    let used = OBJECTS.with_borrow(|items| {
        items
            .iter()
            .map(|obj| match obj {
                Object::Sound(clip) => clip.stereo.len(),
                _ => 0,
            })
            .sum::<usize>()
    });
    MAX_CLIPS.saturating_sub(used)
}

// A selection only borrows frames from its immutable master. Dragging a
// handle back and forth must not spend additional SDK handles or gradually
// fill the clip storage budget. All offsets on the wire are in frames.
struct Selection {
    master: Arc<Clip>,
    range: std::ops::Range<usize>,
}

impl Selection {
    fn read(value: &Value) -> Result<Self, String> {
        let master = handle!(&value[0], Sound);
        let offset = |i: usize| value[i].as_u64().ok_or("invalid sound offset");
        let range = clips::range(offset(1)?, offset(2)?, master.stereo.len() / 8)?;
        Ok(Self { master, range })
    }

    fn samples(&self) -> &[u8] {
        &self.master.stereo[self.range.start * 8..self.range.end * 8]
    }

    fn describe(id: &Value, range: std::ops::Range<usize>, rate: u32) -> Reply {
        let frames = range.len();
        reply(((id, range.start, range.end), f64::from(frames as f32 / rate as f32), frames))
    }
}

fn store(clip: Clip) -> Reply {
    if clip.stereo.len() > remaining() {
        return Err(
            "Playground sound clips use at most 24 MiB. Load them once before the loop.".into(),
        );
    }
    let frames = clip.stereo.len() / 8;
    let rate = clip.rate;
    let id = Value::from(save_index(Object::Sound(Arc::new(clip)))? as i64);
    Selection::describe(&id, 0..frames, rate)
}

fn float(value: &Value) -> Result<f64, String> {
    value
        .as_f64()
        .ok_or_else(|| "expected a finite audio value".into())
}

fn mix(time: &Value, voices: &Value, bursts: &Value, volume: &Value, had_voices: bool) -> Reply {
    let seconds = float(time)? as f32;
    let volume = float(volume)? as f32;
    let actions = voices.as_array().ok_or("expected audio commands")?;
    let bursts = bursts.as_array().ok_or("expected tone or noise commands")?;
    if !(0.0..=0.25).contains(&seconds) || !(0.0..=1.0).contains(&volume)
        || actions.len() > 32 || bursts.len() > 64
    {
        return Err("invalid audio update".into());
    }
    AUDIO.with_borrow_mut(|out| {
        let (sent, carry) = WINDOW.get();
        let window = sound::rv_playback_window(
            out,
            sent,
            seconds,
            carry,
            had_voices || !actions.is_empty() || !bursts.is_empty(),
        );
        let size = window.p_bytes as usize;
        out.truncate(window.p_kept as usize);
        out.resize(size.max(out.len()), 0);
        // A burst can ring past the end of this simulation update. Only
        // advance the cursors of decoded clips by the update duration.
        for entry in bursts {
            let hz = float(&entry[0])? as f32;
            let duration = float(&entry[1])? as f32;
            let gain = float(&entry[2])? as f32;
            let seed = entry[3].as_u64().ok_or("expected noise seed")?;
            if !(0.0..=2.0).contains(&duration) {
                return Err("invalid burst duration".into());
            }
            let length = (duration * RATE as f32) as usize * 8;
            out.resize(length.max(out.len()), 0);
            if !sound::rv_mix_burst(&mut out[..length], hz == 0.0, seed, hz, gain, volume) {
                return Err("invalid audio burst".into());
            }
        }
        let mut cursors = Vec::with_capacity(actions.len());
        for entry in actions {
            let clip = Selection::read(&entry[0])?;
            let pos = sound::rv_play_voice(
                &mut out[..size],
                clip.samples(),
                clip.master.rate.into(),
                float(&entry[1][0])?,
                float(&entry[1][1])?,
                float(&entry[2])? as f32,
                float(&entry[3])? as f32,
                float(&entry[4])? as f32,
                flag(&entry[5])?,
            );
            cursors.push((pos.p_frame, pos.p_phase));
        }
        sound::rv_finish_window(&mut out[..size]);
        WINDOW.set((window.p_bytes, window.p_carry));
        reply((size, cursors, size / 8))
    })
}

pub(super) async fn dispatch(op: &str, v: &Value) -> Reply {
    let (a, b, c, d) = (&v[1], &v[2], &v[3], &v[4]);
    match op {
        "lantern.sound_info" => {
            let clip = Selection::read(a)?;
            let levels = sound::rv_clip_levels(clip.samples());
            let frames = clip.range.len();
            reply((
                clip.master.rate, frames, f64::from(frames as f32 / clip.master.rate as f32),
                f64::from(levels.p_peak), f64::from(levels.p_rms)
            ))
        }
        "lantern.waveform" => {
            let clip = Selection::read(a)?;
            let count = clips::columns(number(b)?)?;
            let mut peaks = vec![0; count * 4];
            if !sound::rv_clip_waveform(&mut peaks, clip.samples()) {
                return Err("Invalid stereo samples".into());
            }
            let data: Vec<f64> = peaks.chunks_exact(4)
                .map(|s| f64::from(f32::from_ne_bytes([s[0], s[1], s[2], s[3]]))).collect();
            reply(data)
        }
        "lantern.sound_slice" => {
            let clip = Selection::read(a)?;
            let span = clips::range(number(b)?, number(c)?, clip.range.len())?;
            let start = clip.range.start + span.start;
            Selection::describe(&a[0], start..start + span.len(), clip.master.rate)
        }
        "lantern.sound_wav" => {
            let clip = Selection::read(a)?;
            if clip.range.len() * 4 + 44 > MAX_TEXT {
                return Err("WAVE output exceeds 128 KiB. Save a shorter sound slice.".into());
            }
            clips::check_stereo(clip.range.len())?;
            byte_reply(clips::wav(Arc::from(clip.samples()), clip.master.rate).await?)
        }
        "lantern.sound" => store(Clip::wave(&bytes(a)?, remaining())?),
        "lantern.pcm" => store(Clip::pcm(bytes(a)?, text(b)?, number(c)?, number(d)?).await?),
        "lantern.pitch" => reply(f64::from(clips::pitch(string(a)?)?)),
        "lantern.note" => {
            let seconds = string(c)?.parse().map_err(|_| "invalid note duration")?;
            store(Clip::note(string(a)?, string(b)?, seconds)?)
        }
        "lantern.melody" => store(Clip::melody(string(a)?, string(b)?, number(c)?)?),
        // The editor uses a separate instance. Render only the supplied
        // score, without running the project or touching its clip handles.
        "preview-melody" => {
            let clip = Clip::melody(string(a)?, string(b)?, number(c)?)?;
            let data = if flag(d)? {
                clips::check_stereo(clip.stereo.len() / 8)?;
                clips::wav(Arc::from(clip.stereo), clip.rate).await?.to_vec()
            } else {
                clip.stereo
            };
            let size = data.len();
            WINDOW.set((size as u64, 0.0));
            AUDIO.with_borrow_mut(|out| *out = data);
            reply((clip.rate, size))
        }
        "mix-voices" => mix(a, b, c, d, flag(&v[5])?),
        _ => Err(format!("unsupported Lantern call {op}")),
    }
}
