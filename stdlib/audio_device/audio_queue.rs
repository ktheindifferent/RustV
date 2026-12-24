// SPDX-License-Identifier: GPL-3.0-only
//! Audio Queue Services owns the buffers. The completion callback only
//! hands one buffer back to the worker. It never allocates or blocks.
use super::{CAPACITY, SLOTS};
use std::{
    ffi::c_void,
    mem::size_of,
    ptr,
    sync::atomic::{AtomicBool, Ordering},
    sync::Arc,
};

type Queue = *mut c_void;
type Callback = unsafe extern "C" fn(*mut c_void, Queue, *mut Buffer);

// AudioStreamBasicDescription, interleaved native signed 16-bit PCM.
#[repr(C)]
struct Description {
    rate: f64,
    format: u32,
    flags: u32,
    packet_bytes: u32,
    packet_frames: u32,
    frame_bytes: u32,
    channels: u32,
    bits: u32,
    reserved: u32,
}

// Only the public prefix of AudioQueueBuffer is accessed. The queue
// itself allocates the complete object and its associated data.
#[repr(C)]
struct Buffer {
    capacity: u32,
    data: *mut u8,
    length: u32,
    ready: *const AtomicBool,
}

#[cfg_attr(
    target_vendor = "apple",
    link(name = "AudioToolbox", kind = "framework")
)]
unsafe extern "C" {
    fn AudioQueueNewOutput(
        format: *const Description,
        callback: Callback,
        context: *mut c_void,
        run_loop: *const c_void,
        mode: *const c_void,
        flags: u32,
        output: *mut Queue,
    ) -> i32;
    fn AudioQueueAllocateBuffer(queue: Queue, capacity: u32, buffer: *mut *mut Buffer) -> i32;
    fn AudioQueueEnqueueBuffer(
        queue: Queue,
        buffer: *mut Buffer,
        count: u32,
        packets: *const c_void,
    ) -> i32;
    fn AudioQueueStart(queue: Queue, time: *const c_void) -> i32;
    fn AudioQueueStop(queue: Queue, immediate: u8) -> i32;
    fn AudioQueueGetProperty(queue: Queue, id: u32, value: *mut u32, size: *mut u32) -> i32;
    fn AudioQueueDispose(queue: Queue, immediate: u8) -> i32;
}

fn checked(status: i32) -> Result<(), String> {
    if status == 0 {
        Ok(())
    } else {
        Err(format!("Audio Queue error {status}"))
    }
}

unsafe extern "C" fn returned(_: *mut c_void, _: Queue, buffer: *mut Buffer) {
    // The pointer was installed before enqueue. The flags remain alive
    // until synchronous disposal prevents further callbacks.
    unsafe {
        (*(*buffer).ready).store(true, Ordering::Release);
    }
}

pub fn alternatives() -> Vec<String> {
    Vec::new()
}

pub struct Stream {
    queue: Queue,
    buffers: [*mut Buffer; SLOTS],
    ready: Arc<[AtomicBool; SLOTS]>,
    started: bool,
    stopping: bool,
}

impl Stream {
    pub fn open(_: &str, channels: usize, rate: u32) -> Result<Option<Self>, String> {
        let stride = channels as u32 * 2;
        let format = Description {
            rate: rate.into(),
            format: u32::from_be_bytes(*b"lpcm"),
            flags: 4 | 8 | if cfg!(target_endian = "big") { 2 } else { 0 },
            packet_bytes: stride,
            packet_frames: 1,
            frame_bytes: stride,
            channels: channels as u32,
            bits: 16,
            reserved: 0,
        };
        let mut queue = ptr::null_mut();
        // A null run loop uses the internal audio thread. No Rust object
        // is passed by reference through the callback context.
        let status = unsafe {
            AudioQueueNewOutput(
                &format,
                returned,
                ptr::null_mut(),
                ptr::null(),
                ptr::null(),
                0,
                &mut queue,
            )
        };
        if status == i32::from_be_bytes(*b"fmt?") {
            return Ok(None);
        }
        checked(status)?;
        let mut stream = Self {
            queue,
            buffers: [ptr::null_mut(); SLOTS],
            ready: Arc::new(std::array::from_fn(|_| AtomicBool::new(true))),
            started: false,
            stopping: false,
        };
        for i in 0..SLOTS {
            // The queue owns even a partially allocated buffer set.
            unsafe {
                checked(AudioQueueAllocateBuffer(
                    queue,
                    (CAPACITY * 2) as u32,
                    &mut stream.buffers[i],
                ))?;
                (*stream.buffers[i]).ready = &stream.ready[i];
            }
        }
        Ok(Some(stream))
    }

    pub fn submit(&mut self, slot: usize, data: &[i16]) -> Result<usize, String> {
        if !self.ready[slot].swap(false, Ordering::Acquire) {
            return Ok(0);
        }
        let buffer = self.buffers[slot];
        let length = std::mem::size_of_val(data);
        // Only this thread can claim a ready slot. Copy the bounded block
        // before enqueue, then leave the data alone until returned().
        unsafe {
            if length > (*buffer).capacity as usize {
                return Err("audio block too large".into());
            }
            ptr::copy_nonoverlapping(data.as_ptr().cast(), (*buffer).data, length);
            (*buffer).length = length as u32;
            checked(AudioQueueEnqueueBuffer(self.queue, buffer, 0, ptr::null()))?;
            if !self.started {
                checked(AudioQueueStart(self.queue, ptr::null()))?;
                self.started = true;
            }
        }
        Ok(data.len())
    }

    pub fn drain(&mut self) -> Result<bool, String> {
        if !self.started {
            return Ok(true);
        }
        // A buffer can be returned before it is audible. Request a
        // non-immediate stop and wait for the device to finish as well.
        if !self.stopping {
            if self.ready.iter().any(|flag| !flag.load(Ordering::Acquire)) {
                return Ok(false);
            }
            unsafe {
                checked(AudioQueueStop(self.queue, 0))?;
            }
            self.stopping = true;
        }
        let mut running = 1u32;
        let mut size = size_of::<u32>() as u32;
        // kAudioQueueProperty_IsRunning returns a UInt32.
        unsafe {
            checked(AudioQueueGetProperty(
                self.queue,
                u32::from_be_bytes(*b"aqrn"),
                &mut running,
                &mut size,
            ))?;
        }
        Ok(running == 0)
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        // Synchronous disposal ends callbacks and releases all buffers.
        if unsafe { AudioQueueDispose(self.queue, 1) } != 0 {
            // Keep the flags alive if a failed disposal can leave
            // callbacks in flight. No Rust allocation backs the PCM.
            let _ = Arc::into_raw(self.ready.clone());
        }
    }
}
