// SPDX-License-Identifier: GPL-3.0-only
#![forbid(unsafe_code)]
use std::path::PathBuf;

include!(concat!(env!("RUSTV_CORE_DIR"), "/audio.rs"));

mod host {
    use super::rustv::RvList;
    use rustv_modules::wav::Playback;
    use std::{cell::RefCell, path::PathBuf, rc::Rc};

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

    // A playback worker owns one device. RustV controls the slots,
    // frame boundaries and timeout for every platform.
    pub struct Output {
        stream: RefCell<rustv_audio_device::Output>,
        start: std::time::Instant,
    }

    pub(super) fn rv_alternatives() -> RvList<String> {
        RvList::new(rustv_audio_device::alternatives())
    }

    pub(super) fn rv_connect(
        name: String,
        channels: u64,
        rate: u64,
    ) -> Result<Option<(Device, u64, u64)>, String> {
        Ok(
            rustv_audio_device::Output::open(&name, channels, rate)?.map(|stream| {
                let device = Output {
                    stream: RefCell::new(stream),
                    start: std::time::Instant::now(),
                };
                (Rc::new(device), channels, rate)
            }),
        )
    }

    pub(super) fn rv_submit(
        device: Device,
        slot: u64,
        data: RvList<i16>,
        offset: u64,
    ) -> Result<u64, String> {
        let pending = data
            .as_slice()
            .get(offset as usize..)
            .ok_or("invalid audio offset")?;
        device.stream.borrow_mut().submit(slot, pending)
    }

    pub(super) fn rv_drain(device: Device) -> Result<bool, String> {
        device.stream.borrow_mut().drain()
    }

    pub(super) fn rv_elapsed(device: Device) -> u64 {
        device.start.elapsed().as_millis() as u64
    }

    pub(super) fn rv_pause(_: Device) {
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
}

pub fn rv_play_wav(path: PathBuf) -> rustv_std::prelude::TaskFuture<Result<(), String>> {
    Box::pin(rustv_std::worker(move || rustv::rv_play_wav(path)))
}
