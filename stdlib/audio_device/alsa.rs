// SPDX-License-Identifier: GPL-3.0-only
//! Nonblocking interleaved playback on the ALSA PCM interface.
use std::{
    ffi::{c_char, c_int, c_long, c_uint, c_ulong, c_void, CStr, CString},
    io::ErrorKind,
    ptr,
};

#[link(name = "asound")]
unsafe extern "C" {
    fn snd_device_name_hint(
        card: c_int,
        interface: *const c_char,
        hints: *mut *mut *mut c_void,
    ) -> c_int;
    fn snd_device_name_get_hint(hint: *const c_void, id: *const c_char) -> *mut c_char;
    fn snd_device_name_free_hint(hints: *mut *mut c_void) -> c_int;
    fn free(p: *mut c_void);
    fn snd_strerror(code: c_int) -> *const c_char;
    fn snd_pcm_open(
        pcm: *mut *mut c_void,
        name: *const c_char,
        stream: c_int,
        mode: c_int,
    ) -> c_int;
    fn snd_pcm_set_params(
        pcm: *mut c_void,
        format: c_int,
        access: c_int,
        channels: c_uint,
        rate: c_uint,
        resample: c_int,
        latency_us: c_uint,
    ) -> c_int;
    fn snd_pcm_writei(pcm: *mut c_void, data: *const c_void, frames: c_ulong) -> c_long;
    fn snd_pcm_state(pcm: *mut c_void) -> c_int;
    fn snd_pcm_prepare(pcm: *mut c_void) -> c_int;
    fn snd_pcm_resume(pcm: *mut c_void) -> c_int;
    fn snd_pcm_drain(pcm: *mut c_void) -> c_int;
    fn snd_pcm_close(pcm: *mut c_void) -> c_int;
}

fn message(code: c_int) -> String {
    // ALSA returns a borrowed, NUL-terminated error string.
    let text = unsafe { snd_strerror(code) };
    if text.is_null() {
        return format!("ALSA error {code}");
    }
    unsafe { CStr::from_ptr(text) }
        .to_string_lossy()
        .into_owned()
}

pub fn alternatives() -> Vec<String> {
    let mut list = ptr::null_mut();
    let mut names = Vec::new();
    // A successful query supplies a null-terminated array. Each hint
    // string is a separate allocation that the caller releases with free.
    unsafe {
        if snd_device_name_hint(-1, c"pcm".as_ptr(), &mut list) < 0 || list.is_null() {
            return names;
        }
        let mut current = list;
        while !(*current).is_null() {
            let field = |key: &CStr| {
                let value = snd_device_name_get_hint(*current, key.as_ptr());
                if value.is_null() {
                    return None;
                }
                let text = CStr::from_ptr(value).to_str().ok().map(str::to_owned);
                free(value.cast());
                text
            };
            if field(c"IOID").as_deref() != Some("Input") {
                if let Some(name) = field(c"NAME") {
                    if !matches!(name.as_str(), "" | "default" | "null") && !names.contains(&name) {
                        names.push(name);
                    }
                }
            }
            current = current.add(1);
        }
        snd_device_name_free_hint(list);
    }
    names
}

pub struct Stream {
    pcm: *mut c_void,
    channels: usize,
}

fn pending(code: c_int) -> bool {
    matches!(
        std::io::Error::from_raw_os_error(-code).kind(),
        ErrorKind::WouldBlock | ErrorKind::Interrupted
    )
}

impl Stream {
    pub fn open(name: &str, channels: usize, rate: u32) -> Result<Option<Self>, String> {
        let name = CString::new(if name.is_empty() { "default" } else { name })
            .map_err(|_| "invalid PCM name")?;
        let mut pcm = ptr::null_mut();
        // SND_PCM_STREAM_PLAYBACK, SND_PCM_NONBLOCK. The handle is
        // exclusively owned by this worker and closed on every exit.
        let code = unsafe { snd_pcm_open(&mut pcm, name.as_ptr(), 0, 1) };
        if code < 0 {
            return Err(message(code));
        }
        let stream = Self { pcm, channels };
        // SND_PCM_FORMAT_S16 in native order, SND_PCM_ACCESS_RW_INTERLEAVED.
        let format = if cfg!(target_endian = "little") { 2 } else { 3 };
        let code = unsafe { snd_pcm_set_params(pcm, format, 3, channels as u32, rate, 1, 80_000) };
        Ok((code >= 0).then_some(stream))
    }

    pub fn submit(&mut self, _: usize, data: &[i16]) -> Result<usize, String> {
        let frames = data.len() / self.channels;
        // writei copies the accepted frames before returning and retains
        // no pointer to the slice. Retry a recovered underrun at this offset.
        let n = unsafe { snd_pcm_writei(self.pcm, data.as_ptr().cast(), frames as c_ulong) };
        if n >= 0 {
            return Ok(n as usize * self.channels);
        }
        if pending(n as c_int) {
            return Ok(0);
        }
        // snd_pcm_recover can wait indefinitely while the machine is
        // suspended. Try one resume per poll and preserve the RustV
        // no-progress deadline. An underrun needs a fresh prepare.
        const XRUN: c_int = 4;
        const SUSPENDED: c_int = 7;
        let code = unsafe {
            match snd_pcm_state(self.pcm) {
                XRUN => snd_pcm_prepare(self.pcm),
                SUSPENDED => {
                    let code = snd_pcm_resume(self.pcm);
                    if code >= 0 || pending(code) {
                        code
                    } else {
                        snd_pcm_prepare(self.pcm)
                    }
                }
                _ => n as c_int,
            }
        };
        if code < 0 && !pending(code) {
            return Err(message(code));
        }
        Ok(0)
    }

    pub fn drain(&mut self) -> Result<bool, String> {
        // The handle remains open until all queued frames have played.
        let code = unsafe { snd_pcm_drain(self.pcm) };
        if code >= 0 {
            Ok(true)
        } else if pending(code) {
            Ok(false)
        } else {
            Err(message(code))
        }
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        // This is the unique handle from snd_pcm_open.
        unsafe {
            snd_pcm_close(self.pcm);
        }
    }
}
