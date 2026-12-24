// SPDX-License-Identifier: GPL-3.0-only
//! A single writer owns each RustV recording for the duration of one push.
use super::{policy, Arc, AudioSpec, AUDIO_MIB};
use std::sync::Mutex;

#[derive(Clone)]
pub struct AudioStream(Arc<Mutex<policy::rv__Recording>>);

impl AudioStream {
    pub(crate) fn open(from: AudioSpec, to: AudioSpec, limit: u64) -> Result<Self, String> {
        let state = policy::rv_audio_stream(from, to, limit, AUDIO_MIB)?;
        Ok(Self(Arc::new(Mutex::new(state))))
    }

    pub(super) fn push(&self, data: Option<Arc<[u8]>>) -> Result<Arc<[u8]>, String> {
        let mut state = self.0.lock().unwrap_or_else(|error| error.into_inner());
        let (samples, next) = match data {
            Some(data) => policy::rv_push_audio(state.clone(), data),
            None => policy::rv_finish_audio(state.clone()),
        }?;
        *state = next;
        Ok(samples)
    }
}
