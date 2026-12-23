// These entry points hide the backend future types from downstream rustc.
// This keeps Tokio, filesystem and formatting code generation in the SDK.
pub use super::*;
use std::pin::Pin;
pub type TaskFuture<T> = Pin<Box<dyn Future<Output = T> + Send>>;

macro_rules! compiled_calls {
    ($(fn $name:ident($($arg:ident: $ty:ty),*) -> $out:ty;)+) => {$(
        pub fn $name($($arg: $ty),*) -> TaskFuture<$out> {
            Box::pin(super::$name($($arg),*))
        }
    )+};
}

compiled_calls! {
    fn rv_print(text: String) -> ();
    fn rv_sleep(ms: u64) -> ();
    fn rv_args() -> RvList<std::path::PathBuf>;
    fn rv_path_text(path: std::path::PathBuf) -> Result<String, String>;
    fn rv_text_words(text: String) -> RvList<String>;
    fn rv_csv_row(cells: RvList<String>) -> String;
    fn rv_mounts() -> Result<RvList<RvMount>, String>;
    fn rv_space(path: std::path::PathBuf) -> Result<RvSpace, String>;
    fn rv_space_with_timeout(path: std::path::PathBuf, ms: u64) -> Result<RvSpace, String>;
    fn rv_write_bytes(path: String, data: Arc<[u8]>) -> ();
}

// Only the contract SDK shares a phase marker across RustV modules. Each
// test runs in its own process and a trial may hand work to other threads.
#[cfg(feature = "contract-probes")]
#[doc(hidden)]
pub mod contract_probes {
    use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

    static ACTIVE: AtomicBool = AtomicBool::new(false);

    pub(super) fn observe(text: &str) {
        if text == "RustV trials done" {
            ACTIVE.store(false, Ordering::SeqCst);
        } else if text
            .strip_prefix("RustV trial ")
            .is_some_and(|s| s.parse::<u64>().is_ok())
        {
            ACTIVE.store(true, Ordering::SeqCst);
        }
    }

    // Record setup and the first later input trial at most once per site.
    pub fn site(seen: &AtomicU8, label: &str) {
        if seen.load(Ordering::Relaxed) != 2 {
            let phase = if active() { 2 } else { 1 };
            if seen.fetch_max(phase, Ordering::Relaxed) < phase {
                eprintln!("RustV SDK site {phase} {label}");
            }
        }
    }

    #[inline]
    pub fn active() -> bool {
        ACTIVE.load(Ordering::SeqCst)
    }
}

pub fn rv_stderr(text: String) -> TaskFuture<()> {
    #[cfg(feature = "contract-probes")]
    contract_probes::observe(&text);
    Box::pin(super::rv_stderr(text))
}

pub fn schedule(child: TaskFuture<()>) -> ChildTask {
    ChildTask(tokio::spawn(trace::child(child)))
}

// Selected only for standalone programs with one application future.
// Timers and blocking operations still use Tokio. With no other runnable
// RustV task, a console write can finish here without a worker handoff.
pub mod serial {
    pub use super::*;

    pub fn run_app(
        main: std::pin::Pin<Box<dyn Future<Output = std::process::ExitCode>>>,
    ) -> std::process::ExitCode {
        tokio::runtime::Builder::new_current_thread()
            .max_blocking_threads(32)
            .enable_all()
            .build()
            .expect("create RustV runtime")
            .block_on(main)
    }

    pub async fn rv_print(text: String) {
        println!("{text}");
    }

    pub async fn rv_stderr(text: String) {
        #[cfg(feature = "contract-probes")]
        contract_probes::observe(&text);
        eprintln!("{text}");
    }
}
