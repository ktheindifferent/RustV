// SPDX-License-Identifier: GPL-3.0-only
// Included only in native test executables compiled for coverage.
// 0 = unseen, 1 = reached, 2 = reached during an input trial. A later
// assertion or another task must never lower a recorded maximum.
static __RUSTV_HITS: [std::sync::atomic::AtomicU8; __RUSTV_PROBES] =
    [const { std::sync::atomic::AtomicU8::new(0) }; __RUSTV_PROBES];

fn __rustv_hit(id: usize) {
    use std::sync::atomic::Ordering::Relaxed;
    let hit = &__RUSTV_HITS[id];
    if let Some(active) = __RUSTV_TRIAL {
        if hit.load(Relaxed) != 2 {
            let phase = if active() { 2 } else { 1 };
            if hit.fetch_max(phase, Relaxed) < phase && phase == 2 {
                let (file, line) = __RUSTV_INPUT_LINES[id];
                if line != 0 {
                    eprintln!("RustV source line {line} {file}");
                }
            }
        }
    } else {
        hit.store(1, Relaxed);
    }
}

struct __RustvHits(std::path::PathBuf);

impl Drop for __RustvHits {
    fn drop(&mut self) {
        let flags: Vec<u8> = __RUSTV_HITS
            .iter()
            .map(|hit| hit.load(std::sync::atomic::Ordering::Relaxed))
            .collect();
        if let Err(e) = std::fs::write(&self.0, flags) {
            eprintln!("cannot write test coverage data: {e}");
        }
    }
}
