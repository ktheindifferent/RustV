// SPDX-License-Identifier: GPL-3.0-only
//! Clones of a generator share a cursor. Hold its lock through all
//! candidate draws, including rejections at a block boundary.
use rustv_std::RvArray;
use std::cell::RefCell;
use std::sync::{Arc, Mutex};

mod stream {
    include!(concat!(env!("RUSTV_CORE_DIR"), "/random_stream.rs"));
}
use stream::rustv as hc;

pub struct Cursor {
    block: hc::rv_Block,
    index: usize,
}

impl Cursor {
    fn next(&mut self) -> u64 {
        if self.index == self.block.p_draws.0.len() {
            self.block = hc::rv_advance(self.block.p_table.clone(), self.block.p_start, false);
            self.index = 0;
        }
        let value = self.block.p_draws.0[self.index];
        self.index += 1;
        value
    }
}

pub type Generator = Arc<Mutex<Cursor>>;

pub(crate) async fn rv_start(key: RvArray<u8, 32>) -> Generator {
    Arc::new(Mutex::new(Cursor {
        block: hc::rv_initialize(hc::RvArray(key.0)),
        index: 0,
    }))
}

pub(crate) async fn rv_sample_stream(generator: Generator, upper: u64) -> Result<u64, String> {
    let cursor = RefCell::new(generator.lock().map_err(|e| e.to_string())?);
    hc::rv_sample(upper, || cursor.borrow_mut().next())
}
