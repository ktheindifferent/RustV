// SPDX-License-Identifier: GPL-3.0-only
//! One paused runtime per test process. Record logical events, never payloads.
//! A replay drives explicit advances from the trace and checks every checkpoint.
use std::cell::RefCell;
use std::collections::VecDeque;
use std::fs::{self, File};
use std::future::Future;
use std::io::Write;
use std::process::ExitCode;
use tokio::time::{Duration, Instant};

struct Clock {
    start: Instant,
    replay: Option<VecDeque<String>>,
    record: Option<File>,
    bytes: usize,
    events: usize,
    failed: bool,
}

thread_local! {
    static CLOCK: RefCell<Option<Clock>> = const { RefCell::new(None) };
}

impl Clock {
    fn event(&mut self, kind: &str, value: &str) -> Result<String, String> {
        let elapsed = self.start.elapsed().as_millis();
        self.events += 1;
        let line = format!("{elapsed} {kind} {value}");
        if let Some(replay) = &mut self.replay {
            let expected = replay.pop_front().unwrap_or_default();
            if kind == "advance" {
                if let Some(ms) = expected.strip_prefix(&format!("{elapsed} advance ")) {
                    if ms.parse::<u64>().is_ok() {
                        return Ok(ms.into());
                    }
                }
            }
            if expected != line {
                self.failed = true;
                return Err(format!(
                    "time replay diverged at event {}: expected {expected:?}, got {line:?}",
                    self.events
                ));
            }
        }
        if let Some(file) = &mut self.record {
            self.bytes += line.len() + 1;
            if self.bytes > 1024 * 1024 {
                self.failed = true;
                return Err("time trace exceeds 1 MiB for this case".into());
            }
            writeln!(file, "{line}").map_err(|e| {
                self.failed = true;
                format!("cannot save time trace: {e}")
            })?;
        }
        Ok(value.into())
    }
}

fn control(kind: &str, value: &str) -> Result<String, String> {
    CLOCK.with_borrow_mut(|slot| {
        slot.as_mut()
            .ok_or("use rustv test --virtual-time")?
            .event(kind, value)
    })
}

pub fn event(name: &str) -> Result<(), String> {
    if !(1..=80).contains(&name.len())
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
    {
        return Err(
            "use 1 to 80 letters, digits, dots, dashes or underscores for a test event".into(),
        );
    }
    control("event", name).map(drop)
}

pub fn selected(branch: &'static str) {
    CLOCK.with_borrow_mut(|slot| {
        if let Some(clock) = slot {
            if let Err(message) = clock.event("select", branch) {
                panic!("{message}");
            }
        }
    });
}

pub async fn advance(ms: u64) -> Result<(), String> {
    let value = control("advance", &ms.to_string())?;
    let duration = Duration::from_millis(value.parse().map_err(|_| "invalid time advance")?);
    if Instant::now().checked_add(duration).is_none() {
        return Err("advance exceeds scheduler clock range".into());
    }
    tokio::time::advance(duration).await;
    Ok(())
}

pub fn run(main: std::pin::Pin<Box<dyn Future<Output = ExitCode>>>) -> ExitCode {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .start_paused(true)
        .build()
        .expect("create virtual test runtime");
    runtime.block_on(async {
        let replay = std::env::var_os("RUSTV_TIME_INPUT").map(|path| {
            fs::read_to_string(path)
                .expect("read time schedule")
                .lines()
                .map(str::to_owned)
                .collect()
        });
        let record = std::env::var_os("RUSTV_TIME_OUTPUT")
            .map(|path| File::create_new(path).expect("create time trace"));
        CLOCK.set(Some(Clock {
            start: Instant::now(),
            record,
            replay,
            bytes: 0,
            events: 0,
            failed: false,
        }));
        let result = main.await;
        let state = CLOCK.take().unwrap();
        if state.replay.is_some_and(|r| !r.is_empty()) {
            eprintln!("time replay ended early after {} events", state.events);
            ExitCode::FAILURE
        } else if state.failed {
            ExitCode::FAILURE
        } else {
            result
        }
    })
}
