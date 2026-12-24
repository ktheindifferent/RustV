// SPDX-License-Identifier: GPL-3.0-only
//! The synchronous PCM16 device boundary. No file handling, conversion
//! or worker threads here. The owning RustV worker polls for progress.
#![deny(unsafe_op_in_unsafe_fn)]

#[cfg(any(
    target_os = "linux",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
#[path = "alsa.rs"]
mod platform;
#[cfg(target_vendor = "apple")]
#[path = "audio_queue.rs"]
mod platform;
#[cfg(windows)]
#[path = "wave_out.rs"]
mod platform;

#[cfg(not(any(
    windows,
    target_vendor = "apple",
    target_os = "linux",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "dragonfly"
)))]
mod platform {
    pub fn alternatives() -> Vec<String> {
        Vec::new()
    }
    pub struct Stream;
    impl Stream {
        pub fn open(_: &str, _: usize, _: u32) -> Result<Option<Self>, String> {
            Err("no audio output device".into())
        }
        pub fn submit(&mut self, _: usize, _: &[i16]) -> Result<usize, String> {
            Err("no audio output device".into())
        }
        pub fn drain(&mut self) -> Result<bool, String> {
            Ok(true)
        }
    }
}

pub use platform::alternatives;

const SLOTS: usize = 4;
const CAPACITY: usize = 4096 + 8;

pub struct Output {
    device: platform::Stream,
    channels: usize,
    finishing: bool,
}

impl Output {
    pub fn open(name: &str, channels: u64, rate: u64) -> Result<Option<Self>, String> {
        if !(1..=8).contains(&channels) || !(8000..=192000).contains(&rate) {
            return Err("invalid audio device configuration".into());
        }
        let channels = channels as usize;
        Ok(
            platform::Stream::open(name, channels, rate as u32)?.map(|device| Self {
                device,
                channels,
                finishing: false,
            }),
        )
    }

    /// Return the number of samples accepted. A busy slot accepts zero.
    pub fn submit(&mut self, slot: u64, samples: &[i16]) -> Result<u64, String> {
        if self.finishing
            || slot >= SLOTS as u64
            || samples.is_empty()
            || samples.len() > CAPACITY
            || samples.len() % self.channels != 0
        {
            return Err("invalid audio device buffer".into());
        }
        self.device.submit(slot as usize, samples).map(|n| n as u64)
    }

    pub fn drain(&mut self) -> Result<bool, String> {
        self.finishing = true;
        self.device.drain()
    }
}
