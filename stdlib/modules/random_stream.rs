// SPDX-License-Identifier: GPL-3.0-only
//! Clones of a generator advance the same cursor. The host provides
//! entropy for unseeded streams and serializes access to each cursor.
use rand::RngCore;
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

pub async fn rv_hc128(seed: Option<u64>) -> Result<Generator, String> {
    let mut bytes = [0u8; 32];
    match seed {
        Some(value) => {
            let encoded = super::binary::rv_pack_uint(value, 8, true)
                .await
                .map_err(|_| "could not encode random seed")?;
            bytes[..8].copy_from_slice(&encoded);
        }
        None => rand::rngs::OsRng
            .try_fill_bytes(&mut bytes)
            .map_err(|e| e.to_string())?,
    }
    Ok(Arc::new(Mutex::new(Cursor {
        block: hc::rv_initialize(hc::RvArray(bytes)),
        index: 0,
    })))
}

pub async fn rv_below(generator: Generator, upper: u64) -> Result<u64, String> {
    let cursor = RefCell::new(generator.lock().map_err(|e| e.to_string())?);
    hc::rv_sample(upper, || cursor.borrow_mut().next())
}
