// SPDX-License-Identifier: GPL-3.0-only
//! Capture the same RustV playback loop with a fixed output format and no device.
#![forbid(unsafe_code)]
use std::io::Write;

include!("../../../build/audio.rs");

mod host {
    use super::rustv::RvList;
    use rustv_modules::wav::Playback;
    use std::{
        cell::{Cell, RefCell},
        path::PathBuf,
        rc::Rc,
    };

    pub type Reader = Rc<RefCell<Playback>>;

    pub fn rv_input(path: PathBuf) -> Result<(Reader, u64, u64, u64), String> {
        let source = Playback::open(path)?;
        let spec = source.info();
        Ok((
            Rc::new(RefCell::new(source)),
            spec.p_channels,
            spec.p_rate,
            spec.p_frames,
        ))
    }

    pub fn rv_block(source: Reader) -> Result<RvList<i16>, String> {
        let samples = source.borrow_mut().block()?;
        assert!(samples.len() <= 4096);
        Ok(RvList::new(samples))
    }

    pub struct Probe {
        mode: String,
        channels: usize,
        clock: Cell<u64>,
        next: Cell<u64>,
        busy: Cell<bool>,
        drains: Cell<u64>,
    }

    pub type Device = Rc<Probe>;

    pub fn rv_alternatives() -> RvList<String> {
        RvList::new(vec!["backup".into()])
    }

    pub fn rv_connect(
        name: String,
        width: u64,
        hz: u64,
    ) -> Result<Option<(Device, u64, u64)>, String> {
        let arg = |i| std::env::args().nth(i).unwrap().parse::<u64>().unwrap();
        let mode = std::env::args().nth(4).unwrap_or_default();
        if mode == "missing" {
            return Err("device unavailable".into());
        }
        if mode == "fallback" {
            if name.is_empty() {
                return Err("default unavailable".into());
            }
            assert_eq!(name, "backup");
            if width != arg(2) || hz != arg(3) {
                return Ok(None);
            }
        }
        let probe = Probe {
            channels: arg(2) as usize,
            mode,
            clock: Cell::new(0),
            next: Cell::new(0),
            busy: Cell::new(true),
            drains: Cell::new(0),
        };
        Ok(Some((Rc::new(probe), arg(2), arg(3))))
    }

    pub fn rv_submit(
        probe: Device,
        slot: u64,
        samples: RvList<i16>,
        offset: u64,
    ) -> Result<u64, String> {
        assert_eq!(probe.next.get(), slot);
        let block = samples.as_slice();
        let n = probe.channels;
        assert!(!block.is_empty() && block.len() < 4096 + n);
        assert_eq!(block.len() % n, 0);
        assert_eq!(offset as usize % n, 0);
        let rest = &block[offset as usize..];
        match probe.mode.as_str() {
            "stall" => return Ok(0),
            "partial" if probe.busy.replace(false) => return Ok(0),
            "overrun" => return Ok(u64::MAX),
            "split" => return Ok(1),
            "error" => return Err("device lost".into()),
            _ => {}
        }
        probe.next.set((slot + 1) % 4);
        probe.busy.set(true);
        let count = if probe.mode == "partial" {
            rest.len().min(n * 3)
        } else {
            rest.len()
        };
        super::write(rest[..count].to_vec());
        Ok(count as u64)
    }

    pub fn rv_drain(probe: Device) -> Result<bool, String> {
        let n = probe.drains.get();
        probe.drains.set(n + 1);
        match probe.mode.as_str() {
            "slow" if n < 2 => Ok(false),
            "slow" => {
                eprintln!("finished after {n} polls");
                Ok(true)
            }
            "hang" => Ok(false),
            "late" => Err("lost during playback".into()),
            _ => Ok(true),
        }
    }

    pub fn rv_elapsed(probe: Device) -> u64 {
        probe.clock.get()
    }

    pub fn rv_pause(probe: Device) {
        // Advance the virtual clock so a timeout never sleeps in a test.
        let now = probe.clock.get();
        assert!(now < 30000 || probe.mode == "partial");
        probe.clock.set(now + 10000);
    }
}

fn write(samples: Vec<i16>) {
    let mut sink = std::io::stdout().lock();
    for sample in samples {
        sink.write_all(&sample.to_le_bytes()).unwrap();
    }
}

fn main() -> Result<(), String> {
    let path = std::env::args_os().nth(1).unwrap().into();
    if std::env::args_os().len() > 2 {
        return rustv::rv_play_wav(path);
    }
    let mut source = rustv_modules::wav::Playback::open(path)?;
    assert_eq!(source.info().p_rate, 8000);
    loop {
        let block = source.block()?;
        if block.is_empty() {
            break;
        }
        assert!(block.len() <= 4096);
        write(block);
    }
    assert!(source.block()?.is_empty());
    Ok(())
}
