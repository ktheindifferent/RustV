// SPDX-License-Identifier: GPL-3.0-only
//! Slice ABI adapter. The properties, checks and pseudo-random draws live in RustV.
#![forbid(unsafe_code)]
use std::{env, panic, process};

// The slice adapter has no SDK. Satisfy the generated coverage hook
// locally. Kernels only run between the trial start and end markers.
extern crate self as rustv_std;
pub mod prelude {
    pub mod contract_probes {
        use std::sync::atomic::{AtomicU8, Ordering::Relaxed};

        fn first_hit(seen: &AtomicU8) -> bool {
            seen.load(Relaxed) != 2 && seen.swap(2, Relaxed) != 2
        }

        pub fn site(seen: &AtomicU8, label: &str) {
            if first_hit(seen) {
                eprintln!("RustV SDK site 2 {label}");
            }
        }

        pub fn body(seen: &AtomicU8, label: &str) {
            if first_hit(seen) {
                eprintln!("{label}");
            }
        }
    }
}

include!("kernel.rs");
#[derive(Clone, Copy)]
enum Case {
    Bytes(fn(u64, &[u8], &mut [u8], &mut [u8], &mut [u8]) -> u64),
    Arrays(fn(u64, &mut [u32], &mut [f32], &mut [f64], &mut [u8], &mut [u8]) -> u64),
}
include!("cases.rs");

fn trial(case: Case, input: u64, capacity: usize) -> Result<(), String> {
    const GUARD: usize = 16;
    const LENGTH: usize = 4096;
    let size = (input % 513) as usize;
    let mut data = [0u8; 512];
    for (i, chunk) in data[..size].chunks_mut(8).enumerate() {
        let word = rustv::rv_contract_draw(input, i as u64).to_le_bytes();
        chunk.copy_from_slice(&word[..chunk.len()]);
    }
    let mut report = [0u8; 256];
    let mut output = vec![0xa5; GUARD + capacity + GUARD];
    let mut work = [0xa5; GUARD + LENGTH + GUARD];
    let scratch = &mut work[GUARD..GUARD + LENGTH];
    let length = match case {
        Case::Bytes(run) => run(
            input,
            &data[..size],
            &mut output[GUARD..GUARD + capacity],
            scratch,
            &mut report,
        ),
        Case::Arrays(run) => {
            let mut words = [0xa5a5a5a5; 256];
            let mut singles = [0.0; 256];
            let mut doubles = [0.0; 256];
            run(
                input,
                &mut words,
                &mut singles,
                &mut doubles,
                scratch,
                &mut report,
            )
        }
    };
    for storage in [&output[..], &work[..]] {
        if storage[..GUARD] != [0xa5; GUARD] || storage[storage.len() - GUARD..] != [0xa5; GUARD] {
            return Err("kernel modified guard bytes".into());
        }
    }
    if length > report.len() as u64 {
        return Err("invalid failure message length".into());
    }
    if length > 0 {
        return Err(String::from_utf8_lossy(&report[..length as usize]).into_owned());
    }
    Ok(())
}

fn main() {
    let name = env::args().nth(1).expect("missing test name");
    let (_, case) = CASES
        .iter()
        .find(|(n, _)| *n == name)
        .expect("unknown kernel test");
    let seed: u64 = env::var("RUSTV_SEED").unwrap().parse().unwrap();
    let count: u64 = env::var("RUSTV_CASES").unwrap().parse().unwrap();
    // Fixed workspace limits. Only two edge cases need large literals.
    let capacity = match name.as_str() {
        "test_kernel_editor_capacity" => 4120 + 16, // largest editor and untouched tail
        "test_kernel_delivery_capacity" => 40 + 80 * 64 + 16, // full work queue and untouched tail
        case if case.starts_with("test_kernel_virtio_") => 36864 + 256, // two ring spans and eight sectors
        case if case.starts_with("test_kernel_photo_") => 32768, // prefix groups and JPEG planes
        case if case.starts_with("test_kernel_png_") => 8192, // inflate tables, filtered rows and guards
        case if case.starts_with("test_kernel_pages_") => 1 << 20, // private EFI tables
        case if case.starts_with("test_kernel_zstd_") => 9 * 131072, // codec buffers with gaps
        "test_kernel_snappy_long_literals" => 3 * (65538 + 32),
        case if case.starts_with("test_kernel_snappy_") => 131072, // table, output and input
        _ => 4096,
    };
    let run = |n| {
        eprintln!("RustV trial {n}");
        let capacity = if name == "test_kernel_snappy_long_literals" && n < 2 {
            3 * (16777217 + 32)
        } else {
            capacity
        };
        if let Err(error) = trial(*case, n, capacity) {
            panic!("{error}");
        }
    };
    let status = panic::catch_unwind(|| {
        if let Ok(input) = env::var("RUSTV_REPLAY") {
            run(input.parse().unwrap());
        } else if let Ok(start) = env::var("RUSTV_FROM_INPUT") {
            let first = start.parse::<u64>().unwrap();
            assert!((1..=100000).contains(&count) && count - 1 <= u64::MAX - first);
            for i in 0..count {
                run(first + i);
            }
        } else {
            let first = if let Ok(start) = env::var("RUSTV_FROM_DRAW") {
                start.parse::<u64>().unwrap()
            } else {
                for &n in EDGES {
                    run(n);
                }
                0
            };
            assert!((1..=100000).contains(&count) && count - 1 <= u64::MAX - first);
            for i in 0..count {
                run(rustv::rv_contract_draw(seed, first + i));
            }
        }
    });
    if status.is_err() {
        eprintln!("FAILED  {name}");
        process::exit(1);
    }
    eprintln!("RustV trials done");
    eprintln!("ok  {name}");
}
