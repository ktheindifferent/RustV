// SPDX-License-Identifier: GPL-3.0-only
//! Link the current host's PCM driver without opening a sound device.
//! Simulate the asynchronous interfaces on their other build hosts.
const SLOTS: usize = 4;
const CAPACITY: usize = 4104;

#[test]
fn reject_bad_formats_before_opening() {
    use rustv_audio_device::Output;
    for (channels, rate) in [(0, 48000), (9, 48000), (1, 0), (2, u64::MAX)] {
        assert!(Output::open("", channels, rate).is_err());
    }
}

#[cfg(not(windows))]
#[path = "../../../stdlib/audio_device/wave_out.rs"]
mod win;

#[cfg(not(windows))]
mod win_tests {
    use super::win;
    use std::{cell::Cell, ffi::c_void, ptr};

    type Handle = *mut c_void;

    #[repr(C, packed)]
    struct Header {
        samples: *const i16,
        bytes: u32,
        recorded: u32,
        user: usize,
        flags: u32,
        loops: u32,
        next: Handle,
        reserved: usize,
    }

    thread_local! {
        static IN_USE: Cell<*mut Header> = const { Cell::new(ptr::null_mut()) };
        static BUSY: Cell<bool> = const { Cell::new(false) };
    }

    #[no_mangle]
    extern "system" fn waveOutGetNumDevs() -> u32 {
        2
    }

    #[no_mangle]
    unsafe extern "system" fn waveOutOpen(
        handle: *mut Handle,
        id: u32,
        format: *const u8,
        callback: usize,
        context: usize,
        flags: u32,
    ) -> u32 {
        assert_eq!(id, u32::MAX);
        assert_eq!((callback, context, flags), (0, 0, 0));
        let bytes = std::slice::from_raw_parts(format, 18);
        assert_eq!(u16::from_ne_bytes(bytes[0..2].try_into().unwrap()), 1);
        if u16::from_ne_bytes(bytes[2..4].try_into().unwrap()) != 2 {
            return 32;
        }
        assert_eq!(u32::from_ne_bytes(bytes[8..12].try_into().unwrap()), 192000);
        *handle = ptr::dangling_mut();
        0
    }

    #[no_mangle]
    unsafe extern "system" fn waveOutPrepareHeader(
        _: Handle,
        header: *mut Header,
        size: u32,
    ) -> u32 {
        assert_eq!(size as usize, size_of::<Header>());
        assert!(IN_USE.replace(header).is_null());
        let flags = (*header).flags;
        assert_eq!(flags, 0);
        0
    }

    #[no_mangle]
    extern "system" fn waveOutWrite(_: Handle, header: *mut Header, _: u32) -> u32 {
        assert_eq!(IN_USE.get(), header);
        BUSY.set(true);
        0
    }

    #[no_mangle]
    unsafe extern "system" fn waveOutUnprepareHeader(
        _: Handle,
        header: *mut Header,
        _: u32,
    ) -> u32 {
        assert_eq!(IN_USE.get(), header);
        if BUSY.replace(false) {
            return 33;
        }
        let len = (*header).bytes;
        assert_eq!(len, 8);
        assert_eq!(
            std::slice::from_raw_parts((*header).samples, 4),
            [-5, 2, 3, 4]
        );
        IN_USE.set(ptr::null_mut());
        0
    }

    #[no_mangle]
    extern "system" fn waveOutReset(_: Handle) -> u32 {
        BUSY.set(false);
        0
    }
    #[no_mangle]
    extern "system" fn waveOutClose(_: Handle) -> u32 {
        assert!(IN_USE.get().is_null());
        0
    }

    #[test]
    fn busy_buffer_stays_owned_until_released() {
        assert_eq!(win::alternatives(), ["0", "1"]);
        assert!(win::Stream::open("", 1, 48000).unwrap().is_none());
        let mut output = win::Stream::open("", 2, 48000).unwrap().unwrap();
        let mut samples = [-5, 2, 3, 4];
        assert_eq!(output.submit(3, &samples).unwrap(), 4);
        samples.fill(0);
        assert_eq!(output.submit(3, &samples).unwrap(), 0);
        assert!(output.drain().unwrap());
        output.submit(0, &[-5, 2, 3, 4]).unwrap();
        drop(output);
    }
}

#[cfg(not(target_vendor = "apple"))]
#[path = "../../../stdlib/audio_device/audio_queue.rs"]
mod mac;

#[cfg(not(target_vendor = "apple"))]
mod mac_tests {
    use super::{mac, CAPACITY, SLOTS};
    use std::{cell::Cell, ffi::c_void, ptr};

    // The C buffer prefix includes a user pointer after the data size.
    #[repr(C)]
    struct Header {
        capacity: u32,
        data: *mut u8,
        length: u32,
        user: *mut c_void,
    }

    type Queue = *mut c_void;
    type Callback = unsafe extern "C" fn(*mut c_void, Queue, *mut Header);
    struct State {
        buffers: Vec<(*mut Header, Vec<u8>)>,
        callback: Callback,
        running: bool,
        stop_requested: bool,
    }

    thread_local! {
        static DEVICE: Cell<*mut State> = const { Cell::new(ptr::null_mut()) };
        static LAST: Cell<*mut Header> = const { Cell::new(ptr::null_mut()) };
    }

    #[no_mangle]
    unsafe extern "C" fn AudioQueueNewOutput(
        spec: *const f64,
        callback: Callback,
        _: Queue,
        _: Queue,
        _: Queue,
        _: u32,
        output: *mut Queue,
    ) -> i32 {
        assert_eq!(*spec, 44100.0);
        let fields = std::slice::from_raw_parts(spec.add(1).cast::<u32>(), 8);
        assert_eq!(fields[0], u32::from_be_bytes(*b"lpcm"));
        assert_eq!(fields[2..], [4, 1, 4, 2, 16, 0]);
        let state = Box::into_raw(Box::new(State {
            buffers: vec![],
            callback,
            running: false,
            stop_requested: false,
        }));
        DEVICE.set(state);
        *output = state.cast();
        0
    }

    #[no_mangle]
    unsafe extern "C" fn AudioQueueAllocateBuffer(
        q: Queue,
        capacity: u32,
        out: *mut *mut Header,
    ) -> i32 {
        let state = &mut *q.cast::<State>();
        assert_eq!(capacity as usize, CAPACITY * 2);
        let mut data = vec![0; capacity as usize];
        *out = Box::into_raw(Box::new(Header {
            capacity,
            data: data.as_mut_ptr(),
            length: 0,
            user: ptr::null_mut(),
        }));
        state.buffers.push((*out, data));
        0
    }

    #[no_mangle]
    unsafe extern "C" fn AudioQueueEnqueueBuffer(
        _: Queue,
        header: *mut Header,
        _: u32,
        _: Queue,
    ) -> i32 {
        assert!(!(*header).user.is_null());
        assert_eq!((*header).length, 4);
        assert!(LAST.replace(header).is_null());
        0
    }

    #[no_mangle]
    unsafe extern "C" fn AudioQueueStart(q: Queue, _: Queue) -> i32 {
        let state = &mut *q.cast::<State>();
        assert!(!state.running);
        state.running = true;
        0
    }

    #[no_mangle]
    unsafe extern "C" fn AudioQueueStop(q: Queue, now: u8) -> i32 {
        let state = &mut *q.cast::<State>();
        assert!(!state.stop_requested && state.running && now == 0);
        state.stop_requested = true;
        0
    }

    #[no_mangle]
    unsafe extern "C" fn AudioQueueGetProperty(
        q: Queue,
        id: u32,
        value: *mut u32,
        length: *mut u32,
    ) -> i32 {
        let state = &mut *q.cast::<State>();
        assert_eq!(id, u32::from_be_bytes(*b"aqrn"));
        assert_eq!(*length, 4);
        assert!(state.stop_requested);
        *value = u32::from(state.running);
        state.running = false;
        0
    }

    #[no_mangle]
    unsafe extern "C" fn AudioQueueDispose(q: Queue, now: u8) -> i32 {
        let state = Box::from_raw(q.cast::<State>());
        assert_eq!(now, 1);
        assert_eq!(state.buffers.len(), SLOTS);
        for (buffer, _) in state.buffers {
            drop(Box::from_raw(buffer));
        }
        DEVICE.set(ptr::null_mut());
        0
    }

    fn acknowledge() {
        let state = DEVICE.get();
        let header = LAST.replace(ptr::null_mut());
        assert!(!state.is_null() && !header.is_null());
        unsafe {
            assert_eq!(ptr::read_unaligned((*header).data.cast::<i16>()), -32768);
            ((*state).callback)(ptr::null_mut(), state.cast(), header);
        }
    }

    #[test]
    fn callback_and_hardware_drain_are_separate() {
        assert!(mac::alternatives().is_empty());
        let mut output = mac::Stream::open("", 2, 44100).unwrap().unwrap();
        assert_eq!(output.submit(1, &[-32768, 32767]).unwrap(), 2);
        assert_eq!(output.submit(1, &[0, 0]).unwrap(), 0);
        acknowledge();
        assert_eq!(output.submit(1, &[-32768, 0]).unwrap(), 2);
        assert!(!output.drain().unwrap());
        acknowledge();
        assert!(!output.drain().unwrap());
        assert!(output.drain().unwrap());
        drop(output);
        assert!(DEVICE.get().is_null());
    }
}

#[cfg(target_os = "linux")]
#[test]
fn null_pcm_requires_complete_frames_and_a_final_drain() {
    use rustv_audio_device::Output;
    // The test runner supplies a private ALSA configuration with only
    // a named null sink. Never fall through to the default sound card.
    let mut pcm = Output::open("rustv_test_sink", 3, 8000).unwrap().unwrap();
    assert!(pcm.submit(0, &[1]).is_err());
    assert!(pcm.submit(0, &[]).is_err());
    assert!(pcm.submit(4, &[1, 2, 3]).is_err());
    assert!(pcm.submit(0, &[0; CAPACITY + 3]).is_err());
    assert_eq!(pcm.submit(2, &[1, 2, 3]).unwrap(), 3);
    assert_eq!(pcm.submit(0, &[0; CAPACITY]).unwrap(), CAPACITY as u64);
    assert!(pcm.drain().unwrap());
    assert!(pcm.submit(0, &[1, 2, 3]).is_err());
}
