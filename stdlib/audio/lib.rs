// SPDX-License-Identifier: GPL-3.0-only
#![forbid(unsafe_code)]
use rustv_modules::wav::Playback;
use std::{path::PathBuf, sync::mpsc, time::Duration, vec};

struct Source {
    decoder: Playback,
    samples: vec::IntoIter<i16>,
    error: mpsc::Sender<String>,
    ended: bool,
}

impl Iterator for Source {
    type Item = i16;

    fn next(&mut self) -> Option<i16> {
        if let Some(sample) = self.samples.next() {
            return Some(sample);
        }
        if self.ended {
            return None;
        }
        match self.decoder.block() {
            Ok(block) => {
                self.ended = block.is_empty();
                self.samples = block.into_iter();
                self.samples.next()
            }
            Err(error) => {
                self.ended = true;
                let _ = self.error.send(error);
                None
            }
        }
    }
}

impl rodio::Source for Source {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> u16 {
        self.decoder.info().p_channels as u16
    }

    fn sample_rate(&self) -> u32 {
        self.decoder.info().p_rate as u32
    }

    fn total_duration(&self) -> Option<Duration> {
        let info = self.decoder.info();
        Some(Duration::from_micros(
            1_000_000 * info.p_frames / info.p_rate,
        ))
    }
}

pub fn rv_play_wav(path: PathBuf) -> rustv_std::prelude::TaskFuture<Result<(), String>> {
    Box::pin(rustv_std::worker(move || {
        let mut decoder = Playback::open(path)?;
        let samples = decoder.block()?.into_iter();
        let (error, errors) = mpsc::channel();
        let source = Source {
            decoder,
            samples,
            error,
            ended: false,
        };
        let (_stream, handle) = rodio::OutputStream::try_default().map_err(|e| e.to_string())?;
        let sink = rodio::Sink::try_new(&handle).map_err(|e| e.to_string())?;
        sink.append(source);
        sink.sleep_until_end();
        match errors.try_recv() {
            Ok(reason) => Err(reason),
            Err(_) => Ok(()),
        }
    }))
}
