// SPDX-License-Identifier: GPL-3.0-only
//! WAV files are processed on the blocking executor.
use rustv_std::{prelude::TaskFuture, worker, RvList};
use std::path::PathBuf;
use std::sync::Arc;

mod host {
    pub(super) fn rv_zeroes(size: u64) -> std::sync::Arc<[u8]> {
        vec![0; size as usize].into()
    }
}

include!(concat!(env!("RUSTV_CORE_DIR"), "/wav.rs"));

pub fn rv_encode_pcm16(
    rate: u64,
    channels: u64,
    samples: RvList<f32>,
) -> TaskFuture<Result<Arc<[u8]>, String>> {
    Box::pin(worker(move || {
        rustv::rv_encode_pcm16(rate, channels, rustv::RvList::new(samples.into_vec()))
    }))
}

pub fn rv_read_pcm16(path: PathBuf) -> TaskFuture<Result<RvList<f32>, String>> {
    Box::pin(async move {
        worker(move || {
            let mut reader = hound::WavReader::open(path).map_err(|e| e.to_string())?;
            if reader.spec().bits_per_sample != 16
                || reader.spec().sample_format != hound::SampleFormat::Int
            {
                return Err("expected 16-bit PCM WAV".into());
            }
            reader
                .samples::<i16>()
                .map(|s| s.map(|v| f32::from(v) / 32768.0))
                .collect::<Result<Vec<_>, _>>()
                .map(RvList::new)
                .map_err(|e| e.to_string())
        })
        .await
    })
}

#[derive(Clone, Copy)]
pub struct Info {
    pub p_channels: u64,
    pub p_rate: u64,
    pub p_frames: u64,
    pub p_bits: u64,
}
pub fn rv_info(path: PathBuf) -> TaskFuture<Result<Info, String>> {
    Box::pin(async move {
        worker(move || {
            let reader = hound::WavReader::open(path).map_err(|e| e.to_string())?;
            let spec = reader.spec();
            Ok(Info {
                p_channels: spec.channels.into(),
                p_rate: spec.sample_rate.into(),
                p_frames: reader.duration().into(),
                p_bits: spec.bits_per_sample.into(),
            })
        })
        .await
    })
}
