//! RustV standard module implementations. The compiler imports only requested namespaces.
use rustv_std::{prelude::TaskFuture, worker, RvList};
use std::path::PathBuf;

// Synchronous RustV modules share one runtime inside the native SDK.
mod native_core {
    include!(concat!(env!("RUSTV_CORE_DIR"), "/native_core.rs"));
}

pub use serde;
pub mod cli;
pub mod algorithms;
pub mod binary;
pub mod collections;
pub mod color;
pub mod crypto;
pub mod docopt;
pub mod geo;
pub mod glob;
pub mod graph;
pub mod grid;
pub mod hash;
pub mod ids;
pub mod music;
pub mod net;
#[path = "net/tls_client.rs"]
mod tls_client;
pub mod pcm;
#[cfg(feature = "graphics")]
pub mod qr;
#[cfg(feature = "graphics")]
pub mod raster;
pub mod resample;
#[cfg(feature = "graphics")]
pub mod sdl;
pub mod seq;
pub mod option;
pub mod result;
#[path = "statistics.rs"]
pub mod stats;
pub mod storage;
pub mod streams;
pub mod system;
pub mod terminal;
pub mod test;
#[path = "../output_file.rs"]
mod output_file;
pub mod toml;
pub mod tween;
pub mod editing;
pub mod history;
pub mod iter;
pub mod uuid;
#[path = "math_values.rs"]
pub mod math;
pub mod matrix;
pub mod fat;
pub mod atlas;
pub mod vision;
pub mod strokes;
pub mod plot;
pub mod dsp;
pub mod tracing;
pub mod transformer;
pub mod http_stream;
// Native loopback servers share the transport. The WebAssembly SDK
// imports the HTTP codec directly and has no socket runtime.
#[doc(hidden)]
#[path = "http/http_listener.rs"]
pub mod http_listener;
pub mod tokenizer;
pub mod packed;
pub mod sensors;
pub mod datagrid;
pub mod sse;
pub mod multipart;
pub mod physics;
pub mod safetensors;
pub mod autodiff;
pub mod initrd;
pub mod disk;
pub mod buffer;
pub mod elf;
pub mod pe;
pub mod uefi;
pub mod arduino;
pub mod firmware;
pub mod source;
pub mod modbus;
pub mod mqtt;
pub mod wire;
pub mod devices;
pub mod html;
pub mod webapp;
pub mod ui;
pub mod layout;
pub mod forms;
pub mod navigation;
pub mod neural;
pub mod tensor;
pub mod numeric;
pub mod parallel;
#[cfg(feature = "full")]
pub mod syntax;
#[path = "regex/regex_text.rs"]
mod regex_text;
#[path = "regex/replace.rs"]
mod replace;
pub mod regex {
    pub use super::regex_text::rv_escape;
    pub use super::replace::*;
}

#[cfg(feature = "full")]
#[path = "json/json_snapshot.rs"]
mod json_snapshot;
#[cfg(feature = "full")]
use rustv_zstd as zstandard;
pub mod json;
#[path = "json/json_scan.rs"]
mod json_scan;
pub mod url;
#[cfg(feature = "full")]
pub mod http;
#[path = "csv/csv_format.rs"]
mod csv_format;
#[path = "csv/csv_stream.rs"]
mod csv_stream;
#[path = "csv/csv_typed.rs"]
mod csv_typed;
pub mod csv {
    pub use super::csv_typed::*;
    pub use super::csv_format::*;
    pub use super::csv_stream::*;
}
pub mod xml;
pub mod wav;
pub mod encoding;
pub mod log;
#[path = "random/entropy.rs"]
mod entropy;
#[path = "random/random_stream.rs"]
mod random_stream;
#[path = "random/seeded.rs"]
mod seeded;
pub mod random;
pub mod ranges;
pub mod time;
#[path = "task/task_cache.rs"]
mod task_cache;
#[path = "task/task_channels.rs"]
mod task_channels;
#[path = "task/task_jobs.rs"]
mod task_jobs;
#[path = "task/task_pool.rs"]
mod task_pool;
pub mod task {
    pub use super::task_cache::*;
    pub use super::task_channels::*;
    pub use super::task_jobs::*;
    pub use super::task_pool::*;

    mod host {
        pub(super) async fn rv_available_cpus() -> Option<u64> {
            std::thread::available_parallelism().ok().map(|count| count.get() as u64)
        }
    }
    pub(super) mod policy {
        #![allow(unused_braces, unused_parens, nonstandard_style)]
        use super::host;
        use rustv_std::prelude::*;
        include!(concat!(env!("RUSTV_CORE_DIR"), "/task.rs"));
    }
    pub use policy::rv_cpu_count;
    pub(crate) use policy::rv__worker_limit as worker_limit;

    // The inline retry macro is also expanded in client crates.
    #[doc(hidden)]
    pub use super::task_cache::state::{
        rv_retry as retry_plan, rv__Retry as RetryPlan, rv__RetryStep as RetryStep,
    };
    #[doc(hidden)]
    pub use super::task_cache::state::{rv__retry_next as retry_next, rv__retry_start as retry_start};
}

pub mod error;
#[path = "text_values.rs"]
pub mod text;
pub mod unicode;

#[cfg(feature = "full")]
pub mod archive;
#[cfg(feature = "full")]
pub mod document;
#[cfg(feature = "full")]
pub mod git;
#[cfg(feature = "full")]
pub mod lfs;
pub mod io;
#[cfg(unix)]
#[path = "net/local_socket.rs"]
mod local_socket;
#[cfg(windows)]
#[path = "net/local_socket_windows.rs"]
mod local_socket_windows;
#[cfg(not(any(unix, windows)))]
#[path = "net/local_socket_unavailable.rs"]
mod local_socket_unavailable;
pub mod process;

pub mod bytes;

#[path = "../tree_walk.rs"]
mod tree_walk;
#[path = "fs/fs_copy.rs"]
mod fs_copy;
#[path = "fs/fs_directory.rs"]
mod fs_directory;
#[path = "fs/fs_paths.rs"]
mod fs_paths;
#[path = "fs/fs_read.rs"]
mod fs_read;
#[path = "fs/fs_write.rs"]
mod fs_write;
#[path = "fs/scoped_fs.rs"]
mod scoped_fs;
#[path = "fs/file_stream.rs"]
mod file_stream;
#[path = "fs/watch.rs"]
mod watch;
#[path = "fs/file_stamp.rs"]
mod file_stamp;
#[path = "fs/stamped_read.rs"]
mod stamped_read;
#[path = "fs/staged_text.rs"]
mod staged_text;
pub mod fs {
    #[allow(unused, nonstandard_style)]
    pub(super) mod policy {
        use crate as rustv_modules;
        use rustv_std::prelude::*;
        include!(concat!(env!("RUSTV_CORE_DIR"), "/fs.rs"));

        mod host {
            pub(super) use crate::watch::rv_install;

            use std::path::PathBuf;
            pub(super) async fn rv_destination(path: PathBuf) -> Result<PathBuf, String> {
                rustv_std::worker(move || crate::fs_directory::destination(path))
                    .await
                    .map_err(|error| error.to_string())
            }
        }
    }
    pub use policy::rv_watch_paths;
    pub use super::fs_write::{
        rv_create_text, rv_replace_text, rv_replace_text_exact, rv_replace_text_preserving_mode,
        rv_replace_text_with_mode,
    };
    pub use super::fs_read::{
        rv_read_bounded, rv_read_bounded_detailed, rv_read_regular_bounded, rv_read_text_bounded,
    };
    pub(super) use super::fs_read::{read_limited, read_limited_vec, regular_reader};
    pub use super::fs_copy::*;
    pub use super::fs_directory::*;
    pub use super::fs_paths::{
        rv_application_dir, rv_checked_join, rv_child_directories, rv_directory, rv_link_kind,
        rv_permissions, rv_sibling,
    };
    pub use super::file_stream::*;
    pub use super::stamped_read::{rv_find_stamped, rv_read_range_stamped, rv_read_stamped, rv_sha256_stamped};
    pub use super::staged_text::{StagedText, rv_stage_text, rv_publish_staged, rv_update_text};
    pub use super::file_stamp::{DirectoryEntry, FileStamp, rv_entries, rv_entry_exists, rv_file_stamp, rv_remove_stamped};
    pub use super::watch::*;
    pub use super::scoped_fs::*;
    use super::*;
    pub fn rv_remove_file(path: PathBuf) -> TaskFuture<Result<(), String>> {
        Box::pin(worker(move || std::fs::remove_file(path).map_err(|e|e.to_string())))
    }
    pub fn rv_canonical(path: PathBuf) -> TaskFuture<Result<PathBuf, String>> {
        Box::pin(worker(move || path.canonicalize().map_err(|e| e.to_string())))
    }

    pub fn rv_is_directory(path: PathBuf) -> TaskFuture<Result<bool, String>> {
        Box::pin(worker(move || Ok(std::fs::metadata(path).map_err(|e| e.to_string())?.is_dir())))
    }
    pub async fn rv_relative_to(path: PathBuf, base: PathBuf) -> Option<PathBuf> {
        path.strip_prefix(base).ok().map(std::path::Path::to_owned)
    }
    pub async fn rv_join(base: PathBuf, child: String) -> PathBuf {
        base.join(child)
    }
    pub async fn rv_display(path: PathBuf) -> String {
        path.display().to_string()
    }
    pub async fn rv_parent(path: PathBuf) -> Option<PathBuf> {
        path.parent().map(|p| p.to_path_buf())
    }
    pub async fn rv_file_name(path: PathBuf) -> Option<PathBuf> {
        path.file_name().map(PathBuf::from)
    }
    pub async fn rv_extension(path: PathBuf) -> Option<PathBuf> {
        path.extension().map(PathBuf::from)
    }
    pub async fn rv_file_stem(path: PathBuf) -> Option<PathBuf> {
        path.file_stem().map(PathBuf::from)
    }
    pub async fn rv_with_file_name(path: PathBuf, name: PathBuf) -> PathBuf {
        path.with_file_name(name)
    }
    pub async fn rv_join_path(base: PathBuf, child: PathBuf) -> PathBuf {
        base.join(child)
    }
    pub async fn rv_to_text(path: PathBuf) -> Option<String> {
        path.into_os_string().into_string().ok()
    }
    pub async fn rv_empty(path: PathBuf) -> bool {
        path.as_os_str().is_empty()
    }
    pub async fn rv_append_os(value: PathBuf, suffix: PathBuf) -> PathBuf {
        let mut name = value.into_os_string();
        name.push(suffix.as_os_str());
        name.into()
    }
    pub async fn rv_os_equal(left: PathBuf, right: PathBuf) -> bool {
        left.as_os_str() == right.as_os_str()
    }
    pub type Lock = std::sync::Arc<std::fs::File>;
    /// Serialize writers on a stable directory inode without creating sidecars.
    pub fn rv_lock_dir(path: PathBuf) -> TaskFuture<Result<Lock, String>> {
        Box::pin(worker(move || {
            #[cfg(target_os = "linux")]
            let directory = {
                use rustix::fs::{open, Mode, OFlags};
                let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
                let fd = open(path, flags, Mode::empty())
                    .map_err(|e| e.to_string())?;
                std::fs::File::from(fd)
            };
            #[cfg(not(target_os = "linux"))]
            let directory = std::fs::File::open(path).map_err(|e| e.to_string())?;
            if !directory.metadata().map_err(|e| e.to_string())?.is_dir() {
                return Err("expected a directory to lock".into());
            }
            directory.lock().map_err(|e| e.to_string())?;
            Ok(std::sync::Arc::new(directory))
        }))
    }
    pub fn rv_lock(path: PathBuf) -> TaskFuture<Result<Lock, String>> {
        Box::pin(worker(move || {
            let mut options = std::fs::OpenOptions::new();
            options.read(true).write(true).create(true).truncate(false);
            #[cfg(target_os = "linux")]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options
                    .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits() as i32)
                    .mode(0o600);
            }
            let file = options.open(path).map_err(|e| e.to_string())?;
            if !file.metadata().map_err(|e| e.to_string())?.is_file() {
                return Err("lock must be a regular file".into());
            }
            file.lock().map_err(|e| e.to_string())?;
            Ok(std::sync::Arc::new(file))
        }))
    }
    #[derive(Clone)]
    pub struct Digest {
        pub p_size: u64,
        pub p_sha1: String,
    }
    pub fn rv_digest(path: PathBuf) -> TaskFuture<Result<Digest, String>> {
        Box::pin(worker(move || {
            use crate::encoding::Sha1;
            let mut file = regular_reader(&path)?;
            let mut hasher = Sha1::new();
            let size = std::io::copy(&mut file, &mut hasher).map_err(|e| e.to_string())?;
            Ok(Digest {
                p_size: size,
                p_sha1: hasher.finish(),
            })
        }))
    }
    pub fn rv_exists(path: PathBuf) -> TaskFuture<Result<bool, String>> {
        Box::pin(worker(move || path.try_exists().map_err(|e| e.to_string())))
    }
    #[derive(Clone)]
    pub struct Directory {
        pub p_location: String,
        pub p_parent: String,
        pub p_children: RvList<String>,
    }
    pub fn rv_create_dirs(path: PathBuf) -> TaskFuture<Result<(), String>> {
        Box::pin(worker(move || {
            std::fs::create_dir_all(&path).map_err(|e| e.to_string())
        }))
    }
}
pub mod env {
    pub async fn rv_temp_dir() -> std::path::PathBuf {
        std::env::temp_dir()
    }

    pub async fn rv_process_id() -> u64 {
        u64::from(std::process::id())
    }

    use super::*;
    pub async fn rv_path(name: String) -> Option<PathBuf> {
        std::env::var_os(name).map(PathBuf::from)
    }
    pub async fn rv_get(name: String) -> Option<String> {
        std::env::var(name).ok()
    }
    pub async fn rv_os() -> String {
        std::env::consts::OS.into()
    }
}

#[cfg(unix)]
#[path = "platform/private_state.rs"]
mod private_state;
#[cfg(windows)]
#[path = "platform/private_state_windows.rs"]
mod private_state;
#[cfg(all(feature = "full", any(unix, windows)))]
pub mod service;
#[cfg(all(feature = "full", any(unix, windows)))]
pub mod vault;

#[cfg(feature = "full")]
pub mod desktop;

#[cfg(all(feature = "full", not(any(unix, windows))))]
#[path = "platform/admin_unavailable.rs"]
mod admin_unavailable;
#[cfg(all(feature = "full", not(any(unix, windows))))]
pub use admin_unavailable::{service,vault};

#[cfg(windows)]
#[path = "platform/windows_private.rs"]
mod windows_private;
