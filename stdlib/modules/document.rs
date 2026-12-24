//! Plaintext extraction with the Linux SDK's isolated document engines.
use rustv_std::{prelude::TaskFuture, worker};
use std::{
    fs,
    io::{Read, Seek, SeekFrom},
    path::PathBuf,
    process::{Command, Stdio},
    sync::Arc,
    time::{Duration, Instant},
};

include!(concat!(env!("RUSTV_CORE_DIR"), "/document.rs"));

pub fn rv_extract(
    sdk: PathBuf,
    extension: String,
    input: Arc<[u8]>,
) -> TaskFuture<Result<String, String>> {
    Box::pin(worker(move || {
        rustv::rv_extract(extension, input.clone(), |plan| {
            convert(&sdk, &input, plan).map_err(|e| e.to_string())
        })
    }))
}
pub fn rv_extract_for(
    sdk: PathBuf,
    extension: String,
    input: Arc<[u8]>,
    timeout_ms: u64,
) -> TaskFuture<Result<String, String>> {
    Box::pin(worker(move || {
        rustv::rv_extract_for(extension, input.clone(), timeout_ms, |plan| {
            convert(&sdk, &input, plan).map_err(|e| e.to_string())
        })
    }))
}

fn convert(
    sdk: &std::path::Path,
    input: &[u8],
    plan: rustv::rv__Conversion,
) -> Result<String, Box<dyn std::error::Error>> {
    let timeout = Duration::from_millis(plan.p_timeout);
    let root = sdk
        .join("engines")
        .canonicalize()
        .map_err(|e| format!("cannot find SDK document engines: {e}"))?;
    let libs = root.join("usr/lib/x86_64-linux-gnu");
    let temp = rustv_temp::Entry::scratch()?;
    let source = temp.path().join("source");
    fs::write(&source, input)?;
    let mut output = rustv_temp::anonymous()?;
    let mut command = Command::new(libs.join("ld-linux-x86-64.so.2"));
    command
        .arg("--library-path")
        .arg(&libs)
        .arg(root.join("usr/bin/bwrap"))
        .env_clear()
        .args([
            "--unshare-all",
            "--die-with-parent",
            "--new-session",
            "--cap-drop",
            "ALL",
            "--ro-bind",
        ])
        .arg(&root)
        .arg("/")
        .args([
            "--proc",
            "/proc",
            "--dev",
            "/dev",
            "--size",
            "167772160",
            "--tmpfs",
            "/work",
            "--size",
            "67108864",
            "--tmpfs",
            "/tmp",
            "--size",
            "33554432",
            "--tmpfs",
            "/dev/shm",
            "--ro-bind",
        ])
        .arg(&source)
        .arg(plan.p_file)
        .args([
            "--chdir",
            "/work",
            "--setenv",
            "HOME",
            "/work",
            "--setenv",
            "PATH",
            "/usr/bin:/bin",
            "--setenv",
            "LANG",
            "C.UTF-8",
            "--setenv",
            "TZ",
            "UTC",
            "--setenv",
            "QT_QPA_PLATFORM",
            "offscreen",
            "--setenv",
            "SAL_USE_VCLPLUGIN",
            "svp",
            "--setenv",
            "DBUS_SESSION_BUS_ADDRESS",
            "/dev/null",
            "--",
            "/usr/bin/prlimit",
            "--as=4294967296",
            "--core=0",
            "--cpu=120",
            "--fsize=33554432",
            "--nofile=256",
            "--nproc=512",
            "--",
            "/bin/sh",
            "-ec",
            "\"$@\" >/dev/null; exec /bin/cat /work/document.txt",
            "document-extract",
        ])
        .args(plan.p_args.into_vec())
        .stdin(Stdio::null())
        .stdout(Stdio::from(output.try_clone()?))
        .stderr(Stdio::null());
    let mut child = command
        .spawn()
        .map_err(|e| format!("cannot start bundled document sandbox: {e}"))?;
    let started = Instant::now();
    loop {
        let status = match child.try_wait() {
            Ok(status) => status,
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(error.into());
            }
        };
        if let Some(status) = status {
            if !status.success() {
                return Err(
                    format!("bundled document sandbox or converter exited with {status}").into(),
                );
            }
            break;
        }
        if started.elapsed() >= timeout {
            let _ = child.kill();
            let _ = child.wait();
            return Err("document conversion exceeded its timeout".into());
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    output.seek(SeekFrom::Start(0))?;
    let mut result = String::new();
    output.take(rustv::rv__output_limit() + 1).read_to_string(&mut result)?;
    Ok(result)
}

fn installed_converters(sdk: &std::path::Path) -> Option<[bool; 3]> {
    let bin = sdk.join("engines/usr/bin");
    let present = |name: &str| {
        let Ok(metadata) = fs::metadata(bin.join(name)) else {
            return false;
        };
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            metadata.is_file() && metadata.permissions().mode() & 0o111 != 0
        }
        #[cfg(not(unix))]
        {
            metadata.is_file()
        }
    };
    (present("bwrap") && present("prlimit")).then(|| {
        [
            present("pdftotext"),
            present("libreoffice"),
            present("ebook-convert"),
        ]
    })
}
pub fn rv_capabilities(sdk: PathBuf) -> TaskFuture<String> {
    Box::pin(worker(move || match installed_converters(&sdk) {
        None => "unavailable (requires bwrap and prlimit)".into(),
        Some(tools) => ["pdf", "office", "ebook"]
            .into_iter()
            .zip(tools)
            .map(|(format, present)| {
                format!(
                    "{format}={}",
                    if present { "available" } else { "unavailable" }
                )
            })
            .collect::<Vec<_>>()
            .join(", "),
    }))
}
pub fn rv_profile(sdk: PathBuf) -> TaskFuture<Result<String, String>> {
    Box::pin(worker(move || {
        use crate::encoding::Sha1;
        let tools = installed_converters(&sdk).unwrap_or_default();
        let formats: Vec<_> = ["pdf", "office", "ebook"]
            .into_iter()
            .zip(tools)
            .filter_map(|(format, present)| present.then_some(format))
            .collect();
        if formats.is_empty() {
            return Ok("none".into());
        }
        let manifest = fs::read(sdk.join("engines/usr/share/rustv-engine-packages.tsv"))
            .map_err(|e| format!("cannot read SDK engine inventory: {e}"))?;
        let mut digest = Sha1::new();
        digest.update(&manifest);
        let hash = digest.finish();
        Ok(format!("{}-{}", formats.join("-"), &hash[..12]))
    }))
}
