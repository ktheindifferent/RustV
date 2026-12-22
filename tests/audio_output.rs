// SPDX-License-Identifier: GPL-3.0-only
//! Capture the same RustV playback loop with a fixed output format and no device.
#![forbid(unsafe_code)]
use std::io::Write;

include!("../build/audio.rs");

mod host {
    use super::rustv::RvList;
    use rustv_modules::wav::Playback;
    use std::{cell::RefCell, path::PathBuf, rc::Rc};

    pub type Reader = Rc<RefCell<Playback>>;
    pub type Device = ();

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

    pub fn rv_output() -> Result<(Device, u64, u64), String> {
        let arg = |i| {
            std::env::args_os()
                .nth(i)
                .unwrap()
                .to_str()
                .unwrap()
                .parse::<u64>()
                .unwrap()
        };
        Ok(((), arg(2), arg(3)))
    }

    pub fn rv_write(_: Device, samples: RvList<i16>) -> Result<(), String> {
        let block = samples.into_vec();
        assert!(!block.is_empty());
        assert!(block.len() < 4096 + rv_output()?.1 as usize);
        super::write(block);
        Ok(())
    }

    pub fn rv_finish(_: Device) -> Result<(), String> {
        Ok(())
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
