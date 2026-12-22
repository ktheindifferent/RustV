// SPDX-License-Identifier: GPL-3.0-only
#![forbid(unsafe_code)]
use std::path::PathBuf;

include!(concat!(env!("RUSTV_CORE_DIR"), "/audio.rs"));

mod host {
    use super::rustv::RvList;
    use cpal::{
        traits::{DeviceTrait, HostTrait, StreamTrait},
        FromSample, SampleFormat, SampleRate, SizedSample, SupportedStreamConfig,
    };
    use rustv_modules::wav::Playback;
    use std::{
        cell::{Cell, RefCell},
        path::PathBuf,
        rc::Rc,
        sync::mpsc::{channel, Receiver, Sender},
        time::Duration,
    };

    pub(crate) type Reader = Rc<RefCell<Playback>>;
    pub(crate) type Device = Rc<Output>;

    pub(super) fn rv_input(path: PathBuf) -> Result<(Reader, u64, u64, u64), String> {
        let source = Playback::open(path)?;
        let spec = source.info();
        Ok((
            Rc::new(RefCell::new(source)),
            spec.p_channels,
            spec.p_rate,
            spec.p_frames,
        ))
    }

    pub(super) fn rv_block(source: Reader) -> Result<RvList<i16>, String> {
        source.borrow_mut().block().map(RvList::new)
    }

    // The worker reads and converts audio ahead of the device. The
    // callback never opens files, decodes samples or waits for a block.
    pub(crate) struct Output {
        _stream: cpal::Stream,
        queue: Sender<Vec<i16>>,
        pending: Cell<usize>,
        events: Receiver<Result<Option<Duration>, String>>,
    }

    impl Output {
        fn event(&self) -> Result<Option<Duration>, String> {
            self.events
                .recv_timeout(Duration::from_secs(30))
                .map_err(|_| "audio device stopped responding".to_string())?
        }
    }

    pub(super) fn rv_write(device: Device, data: RvList<i16>) -> Result<(), String> {
        // Keep at most four blocks queued. An empty block is the end marker.
        let n = device.pending.get();
        if n == 4 {
            device.event()?;
        } else {
            device.pending.set(n + 1);
        }
        device
            .queue
            .send(data.into_vec())
            .map_err(|_| "audio device closed".to_string())
    }

    pub(super) fn rv_finish(device: Device) -> Result<(), String> {
        device
            .queue
            .send(Vec::new())
            .map_err(|_| "audio device closed".to_string())?;
        loop {
            if let Some(latency) = device.event()? {
                // The last buffer may still be waiting for the hardware.
                std::thread::sleep(latency);
                return Ok(());
            }
        }
    }

    fn connect<T: SizedSample + FromSample<i16>>(
        device: &cpal::Device,
        config: &SupportedStreamConfig,
    ) -> Result<Device, String> {
        let (queue, blocks) = channel::<Vec<i16>>();
        let (ready, events) = channel();
        let errors = ready.clone();
        let mut current = Vec::new().into_iter();
        let rate = f64::from(config.sample_rate().0) * f64::from(config.channels());
        let stream = device
            .build_output_stream(
                &config.config(),
                move |buffer: &mut [T], info| {
                    let length = buffer.len();
                    let mut out = buffer;
                    while !out.is_empty() {
                        if current.len() == 0 {
                            let Ok(next) = blocks.try_recv() else { break };
                            if next.is_empty() {
                                let time = info.timestamp();
                                let queued = time
                                    .playback
                                    .duration_since(&time.callback)
                                    .unwrap_or_default();
                                let final_block =
                                    Duration::from_secs_f64((length - out.len()) as f64 / rate);
                                let _ = ready.send(Ok(Some(queued + final_block)));
                                break;
                            }
                            current = next.into_iter();
                            let _ = ready.send(Ok(None));
                        }
                        let (part, rest) = out.split_at_mut(out.len().min(current.len()));
                        for (sample, input) in part.iter_mut().zip(&mut current) {
                            *sample = T::from_sample(input);
                        }
                        out = rest;
                    }
                    out.fill(T::EQUILIBRIUM);
                },
                move |error| {
                    let _ = errors.send(Err(error.to_string()));
                },
                None,
            )
            .map_err(|e| e.to_string())?;
        stream.play().map_err(|e| e.to_string())?;
        Ok(Rc::new(Output {
            _stream: stream,
            queue,
            pending: Cell::new(0),
            events,
        }))
    }

    type Opened = (Device, u64, u64);

    fn open(device: &cpal::Device, spec: SupportedStreamConfig) -> Result<Opened, String> {
        let stream = match spec.sample_format() {
            SampleFormat::I8 => connect::<i8>(device, &spec),
            SampleFormat::I16 => connect::<i16>(device, &spec),
            SampleFormat::I32 => connect::<i32>(device, &spec),
            SampleFormat::I64 => connect::<i64>(device, &spec),
            SampleFormat::U8 => connect::<u8>(device, &spec),
            SampleFormat::U16 => connect::<u16>(device, &spec),
            SampleFormat::U32 => connect::<u32>(device, &spec),
            SampleFormat::U64 => connect::<u64>(device, &spec),
            SampleFormat::F32 => connect::<f32>(device, &spec),
            SampleFormat::F64 => connect::<f64>(device, &spec),
            _ => Err("unsupported audio device format".to_string()),
        }?;
        Ok((stream, spec.channels().into(), spec.sample_rate().0.into()))
    }

    fn output(device: cpal::Device) -> Result<Opened, String> {
        let default = device.default_output_config().map_err(|e| e.to_string())?;
        open(&device, default).or_else(|error| {
            let mut choices: Vec<_> = device
                .supported_output_configs()
                .map_err(|e| e.to_string())?
                .collect();
            choices.sort_by(|a, b| b.cmp_default_heuristics(a));
            for range in choices {
                for rate in [
                    range.max_sample_rate(),
                    SampleRate(44100),
                    range.min_sample_rate(),
                ] {
                    if let Some(config) = range.try_with_sample_rate(rate) {
                        if let Ok(stream) = open(&device, config) {
                            return Ok(stream);
                        }
                    }
                }
            }
            Err(error)
        })
    }

    pub(super) fn rv_output() -> Result<Opened, String> {
        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or("no audio output device")?;
        output(device).or_else(|error| {
            host.output_devices()
                .ok()
                .and_then(|mut devices| devices.find_map(|d| output(d).ok()))
                .ok_or(error)
        })
    }
}

pub fn rv_play_wav(path: PathBuf) -> rustv_std::prelude::TaskFuture<Result<(), String>> {
    Box::pin(rustv_std::worker(move || rustv::rv_play_wav(path)))
}
