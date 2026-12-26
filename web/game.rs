// SPDX-License-Identifier: GPL-3.0-only
//! A Worker owns the whole WebAssembly instance. Each message polls the
//! program once, ending at the next frame boundary or at program exit.
#[cfg(not(feature = "console-only"))]
use super::replay_format::{Step, BUTTONS, BYTE_LIMIT};
#[cfg(feature = "console-only")]
const BYTE_LIMIT: usize = 2 * 1024 * 1024;
use super::*;
use crate::json_scan::rustv as messages;
use std::cell::RefCell;
use std::path::PathBuf;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

type Options = messages::rv__WebOptions;
type Response = messages::rv__WebReply;

impl Default for Options {
    fn default() -> Self { messages::rv__web_options() }
}

impl Default for Response {
    fn default() -> Self { messages::rv__web_pending() }
}

#[derive(Default)]
struct Browser {
    bytes: Vec<u8>,
    reply: Response,
    #[cfg(not(feature = "console-only"))]
    audio: Vec<f32>,
    file: Option<Arc<[u8]>>,
    #[cfg(not(feature = "console-only"))]
    image: Option<FrameCapture>,
    #[cfg(not(feature = "console-only"))]
    drawing: Option<rv_Frame>,
    options: Options,
    consumed: usize,
    #[cfg(not(feature = "console-only"))]
    input: Option<Step>,
    #[cfg(not(feature = "console-only"))]
    running: bool,
    printed: usize,
}

type Program = Pin<Box<dyn Future<Output = Result<u8, String>>>>;

thread_local! {
    static STATE: RefCell<Browser> = RefCell::default();
    static APP: RefCell<Option<Program>> = const { RefCell::new(None) };
}

pub fn arguments() -> Vec<PathBuf> {
    STATE.with_borrow(|b| b.options.p_args.as_slice().iter().map(PathBuf::from).collect())
}

pub fn read_line() -> Option<String> {
    STATE.with_borrow_mut(|b| {
        let remaining = &b.options.p_stdin[b.consumed..];
        if remaining.is_empty() {
            return None;
        }
        if let Some((line, _)) = remaining.split_once('\n') {
            b.consumed += line.len() + 1;
            Some(line.strip_suffix('\r').unwrap_or(line).to_owned())
        } else {
            b.consumed += remaining.len();
            Some(remaining.to_owned())
        }
    })
}

pub fn write(text: &str, error: bool, newline: bool) {
    STATE.with_borrow_mut(|b| {
        const MAX: usize = 64 * 1024;
        if b.printed >= MAX {
            return;
        }
        let output = if error {
            &mut b.reply.p_stderr
        } else {
            &mut b.reply.p_stdout
        };
        b.printed = b.printed.saturating_add(text.len()).saturating_add(usize::from(newline));
        if b.printed > MAX {
            output.push_str("[output limit reached]\n");
        } else {
            output.push_str(text);
            if newline {
                output.push('\n');
            }
        }
    });
}

// Keep the most recent write alive only until the host asks for the
// next input slot. The browser offers a download on an explicit click.
pub fn offer_file(path: String, data: Arc<[u8]>) {
    STATE.with_borrow_mut(|b| {
        if data.len() > 8 * 1024 * 1024 {
            b.reply.p_error = Some("Web game output files must fit in 8 MiB".into());
            return;
        }
        let name = path.rsplit(['/', '\\']).next().unwrap_or("");
        let name = if name.len() > 240 { "rustv-output.bin" } else { name };
        b.reply.p_file = Some((name.into(), data.len() as u64));
        b.file = Some(data);
    });
}

pub fn file_bytes() -> *const u8 {
    STATE.with_borrow(|b| b.file.as_ref().map_or(std::ptr::null(), |data| data.as_ptr()))
}

// Only these buffers cross the JS boundary. Pointers are offsets in the
// instance's own linear memory and are read before the next host call.
pub fn reserve(len: usize) -> *mut u8 {
    STATE.with_borrow_mut(|b| {
        // A serialized tape can be escaped a second time in Options.
        if len > BYTE_LIMIT * 6 + 64 * 1024 {
            return std::ptr::null_mut();
        }
        b.file = None;
        b.bytes.resize(len, 0);
        b.bytes.as_mut_ptr()
    })
}

pub fn message() -> *const u8 {
    STATE.with_borrow(|b| b.bytes.as_ptr())
}

#[cfg(not(feature = "console-only"))]
pub fn pixels() -> *const u8 {
    STATE.with_borrow(|b| {
        b.image
            .as_ref()
            .map_or(std::ptr::null(), |image| image.rgba().as_ptr())
    })
}

#[cfg(not(feature = "console-only"))]
pub fn samples() -> *const f32 {
    STATE.with_borrow(|b| b.audio.as_ptr())
}

pub trait WebExit {
    fn finish(self) -> Result<u8, String>;
}
impl WebExit for () {
    fn finish(self) -> Result<u8, String> {
        Ok(0)
    }
}
impl WebExit for u64 {
    fn finish(self) -> Result<u8, String> {
        Ok(self.try_into().unwrap_or(1))
    }
}
impl<T: WebExit> WebExit for Result<T, String> {
    fn finish(self) -> Result<u8, String> {
        self?.finish()
    }
}

pub fn start<T: WebExit>(main: impl Future<Output = T> + 'static, console: bool) -> usize {
    let options = STATE.with_borrow(|b| messages::rv__web_launch(b.bytes.as_slice().into(), console));
    let mut options = match options {
        Ok(value) => value,
        Err(error) => return respond(Err(error)),
    };
    let invalid_saves = !crate::storage::restore(options.p_saves.take().as_deref());
    STATE.replace(Browser {
        options,
        #[cfg(not(feature = "console-only"))]
        input: Some(messages::rv__input_empty()),
        reply: Response {
            p_console: console,
            #[cfg(not(feature = "console-only"))]
            p_buttons: (!console).then(|| messages::RvList::new(
                BUTTONS.iter().map(|name| (*name).to_owned()).collect()
            )),
            p_invalid_saves: invalid_saves,
            ..Response::default()
        },
        ..Browser::default()
    });
    APP.replace(Some(Box::pin(async move { main.await.finish() })));
    advance()
}

#[cfg(not(feature = "console-only"))]
pub fn step() -> usize {
    let input = STATE.with_borrow(|b| super::replay_format::live(&b.bytes));
    let input = match input {
        Ok(value) => value,
        Err(error) => return respond(Err(error)),
    };
    STATE.with_borrow_mut(|b| b.input = Some(input));
    advance()
}

// A still can be produced by a helper, and later drawings can change it
// through a cloned handle. Take the pixels only once, when main returns.
#[cfg(not(feature = "console-only"))]
pub(super) fn remember(frame: &rv_Frame, drawn: bool) {
    STATE.with_borrow_mut(|b| {
        if !b.running && b.drawing.as_ref().is_none_or(|old| drawn && !Arc::ptr_eq(&old.0, &frame.0)) {
            b.drawing = Some(frame.clone());
        }
    });
}

fn finish(result: Result<u8, String>) -> Result<u8, String> {
    let status = match result {
        Err(message) if STATE.with_borrow(|b| b.reply.p_console) => {
            write(&format!("Error: {message}"), true, true);
            return Ok(1);
        }
        other => other?,
    };
    #[cfg(feature = "console-only")]
    return Ok(status);
    #[cfg(not(feature = "console-only"))]
    STATE.with_borrow_mut(|b| {
        if !b.running && !b.reply.p_console {
            if b.options.p_record || b.options.p_replay.is_some() {
                return Err("a still drawing has no input to record or replay".into());
            }
            if status != 0 {
                return Err(format!("drawing exited with code {status}"));
            }
            let last = b.drawing.take().ok_or("the program did not create a canvas")?;
            let frame = FrameCapture::from_frame(&last.lock());
            b.reply.p_width = frame.width() as u64;
            b.reply.p_height = frame.height() as u64;
            b.reply.p_still = true;
            b.image = Some(frame);
        }
        Ok(status)
    })
}

fn advance() -> usize {
    let Some(mut program) = APP.take() else {
        return respond(Err("The Lantern game has stopped".into()));
    };
    match program
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Pending if STATE.with_borrow(|b| b.reply.p_game.is_some()) => {
            APP.replace(Some(program));
            respond(Ok(None))
        }
        Poll::Pending => respond(Err("Only lantern.run can suspend a web program".into())),
        Poll::Ready(out) => respond(finish(out).map(Some)),
    }
}

fn respond(result: Result<Option<u8>, String>) -> usize {
    STATE.with_borrow_mut(|b| {
        let mut reply = std::mem::take(&mut b.reply);
        match result {
            Ok(status) => reply.p_status = status.map(u64::from),
            Err(message) => reply.p_error = Some(message),
        }
        if reply.p_error.is_none() && reply.p_status.unwrap_or_default() == 0 {
            reply.p_saves = crate::storage::take_changes();
        }
        b.bytes = messages::rv__web_message(reply).into_bytes();
        b.bytes.len()
    })
}

#[cfg(not(feature = "console-only"))]
pub async fn rv_run<S, F>(window: rv_Window, mut state: S, mut callback: F) -> Result<(), String>
where
    F: AsyncFnMut(rv_Frame, rv_Input, S) -> Result<Option<S>, String>,
{
    let (width, height) = check_window(&window)?;
    if window.p_fullscreen || window.p_capture_mouse {
        return Err("Web games start in a page. Leave fullscreen and capture_mouse off".into());
    }
    if STATE.with_borrow_mut(|b| std::mem::replace(&mut b.running, true)) {
        return Err("Call lantern.run once in a web game".into());
    }
    let mut stream = match STATE.with_borrow_mut(|b| {
        b.drawing = None;
        b.options.p_replay.take()
    }) {
        Some(source) => replay::Stream::play(source.as_bytes(), &window)?,
        None => replay::Stream::Live,
    };
    let page = rv_frame(window.p_width, window.p_height).await?;
    let record = stream.length().is_none() && STATE.with_borrow(|b| b.options.p_record);
    let dt = 1.0 / window.p_fps as f32;
    let mut text_input = window.p_text_input;
    let mut audio = Audio::new(44100, window.p_volume);
    let mut voices = Vec::new();
    let (mut keys, mut buttons) = (0, 0);
    let mut previous = replay::Previous::default();
    let mut number = 0;
    let mut seconds = 0.0_f64;
    loop {
        let step = std::future::poll_fn(|_| {
            STATE.with_borrow_mut(|b| b.input.take().map_or(Poll::Pending, Poll::Ready))
        })
        .await;
        let commands = effects::Commands::new(window.p_audio, &voices);
        let mut event = rv_Input {
            p_frame: number,
            p_dt: dt,
            p_elapsed: seconds as f32,
            p_mouse_x: 0.0,
            p_mouse_y: 0.0,
            p_mouse_dx: 0.0,
            p_mouse_dy: 0.0,
            p_wheel: 0.0,
            p_left: false,
            p_right: false,
            p_clicked: false,
            p_click_x: 0.0,
            p_click_y: 0.0,
            p_left_pressed: false,
            p_left_released: false,
            p_right_pressed: false,
            p_right_released: false,
            p_gamepad: false,
            p_focused: true,
            p_focus_lost: false,
            p_focus_gained: false,
            p_audio: window.p_audio,
            p_fullscreen: false,
            p_captured: false,
            p_maximized: false,
            p_minimized: false,
            p_resized: number == 0,
            p_text: String::new(),
            down: 0,
            pressed: 0,
            repeated: 0,
            released: 0,
            pad: gamepad::Gamepad::default(),
            contacts: Default::default(),
            commands: commands.clone(),
        };
        if stream.length().is_some() {
            stream.tick(&mut event, keys, buttons)?;
        } else {
            replay::apply_step(&mut event, &step, true, dt, keys, buttons, &mut previous);
            if !text_input {
                event.p_text.clear();
            }
        }
        keys = event.down;
        buttons = event.pad.down;
        let elapsed = event.p_dt;
        seconds += f64::from(elapsed);
        if record {
            STATE.with_borrow_mut(|b| b.reply.p_recorded = Some(replay::capture(&event)));
        }
        let next = callback(page.clone(), event, state).await;
        // Limit device catch-up without discarding the elapsed time seen by
        // the simulation. Playback is interleaved stereo at 44.1 kHz.
        let slice = elapsed.min(0.25);
        if window.p_audio {
            lantern_engine::rustv_audio_begin(&mut audio, slice);
        }
        let had_voices = !voices.is_empty();
        commands.finish(
            next.is_ok(),
            &mut audio,
            &mut text_input,
            &mut voices,
            slice,
        );
        let next = next?;
        let image = FrameCapture::from_frame(&page.lock());
        STATE.with_borrow_mut(|b| {
            b.image = Some(image);
            b.reply.p_width = width as u64;
            b.reply.p_height = height as u64;
            b.audio.clear();
            if window.p_audio {
                let mix = lantern_engine::rustv_audio_samples(&mut audio);
                let playing = had_voices || !voices.is_empty();
                if playing || mix.iter().any(|&sample| sample != 0.0) {
                    // The worker owns the unplayed tail and carries partial
                    // frames across ticks. Its slice is exactly one block.
                    // Older archives return the entire burst immediately.
                    b.reply.p_segment = if cfg!(lantern_audio_blocks) {
                        (mix.len() / 2) as u64
                    } else if playing {
                        (slice * 44100.0) as usize as u64
                    } else {
                        0
                    };
                    b.audio.extend_from_slice(mix);
                }
            }
            b.reply.p_samples = b.audio.len() as u64;
            b.reply.p_game = Some(messages::rv__WebGame(
                number, window.p_title.clone(), window.p_fps, window.p_audio,
                text_input, window.p_volume, stream.length(), record,
            ));
        });
        number += 1;
        let Some(next) = next else { break };
        if stream.length() == Some(number) {
            break;
        }
        state = next;
    }
    Ok(())
}
