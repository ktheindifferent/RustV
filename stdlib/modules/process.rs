// SPDX-License-Identifier: GPL-3.0-only
//! Execute an explicitly requested program with its argument vector intact.
use rustv_std::{prelude::TaskFuture, worker, RvList};
use std::{
    io::{BufRead, Read, Write},
    path::PathBuf,
    process::{Command, Stdio},
    sync::Arc,
};

include!(concat!(env!("RUSTV_CORE_DIR"), "/process.rs"));
pub type CapturedOutput = rustv::rv_CapturedOutput;

fn error(e: impl std::fmt::Display) -> String {
    e.to_string()
}

mod host {
    use super::*;

    pub(super) fn rv_program_file() -> Result<Option<PathBuf>, String> {
        match std::env::current_exe() {
            Ok(file) => Ok(Some(file)),
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => Ok(None),
            Err(e) => Err(error(e)),
        }
    }

    pub(super) fn rv_child_path(base: PathBuf, relative: String) -> PathBuf {
        base.join(relative)
    }
    pub(super) fn rv_file_exists(file: PathBuf) -> bool {
        file.is_file()
    }

    pub(super) fn rv_receive(
        program: PathBuf,
        argv: rustv::RvList<PathBuf>,
        budget: u64,
        check: impl Fn(Option<u64>) -> Result<(), String>,
    ) -> Result<(bool, String, Result<String, String>), String> {
        let mut child = Command::new(program)
            .args(argv.elements())
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(error)?;
        let mut data = Vec::new();
        let count = child
            .stdout
            .take()
            .expect("piped stdout")
            .take(budget)
            .read_to_end(&mut data)
            .ok()
            .map(|n| n as u64);
        // Reap a rejected writer before returning, even when the pipe is full.
        if let Err(message) = check(count) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(message);
        }
        let status = child.wait().map_err(error)?;
        Ok((
            status.success(),
            status.to_string(),
            String::from_utf8(data).map_err(error),
        ))
    }

    pub(super) fn rv_separate(
        program: PathBuf,
        argv: rustv::RvList<String>,
    ) -> Result<(bool, Arc<[u8]>, Arc<[u8]>), String> {
        let output = Command::new(program)
            .args(argv.elements())
            .output()
            .map_err(error)?;
        Ok((
            output.status.success(),
            output.stdout.into(),
            output.stderr.into(),
        ))
    }
}

pub fn rv_read_text(
    program: PathBuf,
    args: RvList<String>,
    maximum: u64,
) -> TaskFuture<Result<String, String>> {
    Box::pin(worker(move || {
        rustv::rv_read_text(
            program,
            rustv::RvList::from_shared(args.into_shared()),
            maximum,
        )
    }))
}

pub fn rv_shell_text(
    sdk: PathBuf,
    script: String,
    maximum: u64,
) -> TaskFuture<Result<String, String>> {
    Box::pin(worker(move || {
        rustv::rv_shell_text(
            sdk,
            script,
            maximum,
            cfg!(target_os = "linux"),
            cfg!(windows),
        )
    }))
}

pub fn rv_capture_command(
    program: PathBuf,
    args: RvList<String>,
) -> TaskFuture<Result<CapturedOutput, String>> {
    Box::pin(worker(move || {
        rustv::rv_capture_command(program, rustv::RvList::from_shared(args.into_shared()))
    }))
}

pub fn rv_run_inherited(
    program: PathBuf,
    args: RvList<String>,
) -> TaskFuture<Result<Option<String>, String>> {
    Box::pin(worker(move || {
        let status = Command::new(program)
            .args(args.elements())
            .status()
            .map_err(error)?;
        rustv::rv_run_inherited(status.success(), status.to_string())
    }))
}

/// Stream an invocation of this installed executable with stdout and stderr
/// merged in arrival order. The reader retains at most 64 KiB from each line.
pub struct ChildOutput {
    child: std::process::Child,
    reader: std::io::BufReader<std::io::PipeReader>,
}
impl Drop for ChildOutput {
    fn drop(&mut self) {
        if matches!(self.child.try_wait(), Ok(None)) {
            let _ = self.child.kill();
        }
        let _ = self.child.wait();
    }
}
pub type Invocation = std::sync::Arc<std::sync::Mutex<ChildOutput>>;

pub(crate) use rustv::rv_executable as current_program;

fn native_paths(args: RvList<PathBuf>) -> rustv::RvList<PathBuf> {
    rustv::RvList::from_shared(args.into_shared())
}

fn command(
    plan: rustv::rv__Launch,
    shared: impl IntoIterator<Item = Stdio>,
) -> Result<Command, String> {
    use rustv::rv__Redirect as Redirect;
    let mut streams = shared.into_iter();
    let mut connect = |route| match route {
        Redirect::v_Closed => Ok(Stdio::null()),
        Redirect::v_Inherited => Ok(Stdio::inherit()),
        Redirect::v_Piped => Ok(Stdio::piped()),
        Redirect::v_Shared => streams.next().ok_or("missing shared child stream"),
    };
    let mut child = Command::new(plan.p_program);
    child
        .args(plan.p_arguments.elements())
        .stdin(connect(plan.p_input)?)
        .stdout(connect(plan.p_output)?)
        .stderr(connect(plan.p_errors)?);
    Ok(child)
}

pub fn rv_start_self(args: RvList<PathBuf>) -> TaskFuture<Result<Invocation, String>> {
    Box::pin(
        async move { merged(rustv::rv_start_self(current_program(), native_paths(args))?).await },
    )
}

pub fn rv_start_program(
    program: PathBuf,
    args: RvList<PathBuf>,
) -> TaskFuture<Result<Invocation, String>> {
    merged(rustv::rv_start_program(program, native_paths(args)))
}

fn merged(plan: rustv::rv__Launch) -> TaskFuture<Result<Invocation, String>> {
    Box::pin(worker(move || {
        let (reader, writer) = std::io::pipe().map_err(error)?;
        let output = [
            Stdio::from(writer.try_clone().map_err(error)?),
            writer.into(),
        ];
        let child = command(plan, output)?.spawn().map_err(error)?;
        Ok(std::sync::Arc::new(std::sync::Mutex::new(ChildOutput {
            child,
            reader: std::io::BufReader::new(reader),
        })))
    }))
}
pub fn rv_next_line(job: Invocation) -> TaskFuture<Result<Option<String>, String>> {
    Box::pin(worker(move || {
        let mut job = job.lock().map_err(error)?;
        let mut data = Vec::new();
        (&mut job.reader)
            .take(rustv::rv__line_limit())
            .read_until(b'\n', &mut data)
            .map_err(error)?;
        rustv::rv_next_line(data.into(), || {
            job.reader.skip_until(b'\n').map(|_| ()).map_err(error)
        })
    }))
}

pub fn rv_finish(job: Invocation) -> TaskFuture<Result<u64, String>> {
    Box::pin(worker(move || {
        let status = job.lock().map_err(error)?.child.wait().map_err(error)?;
        rustv::rv_finish(status.code().map(|n| n as u64))
    }))
}

/// Launch another invocation of the installed program without attaching it
/// to the caller's terminal. Both output streams go to a private append log.
pub fn rv_background_self(
    arguments: RvList<PathBuf>,
    log: PathBuf,
    rotate_bytes: u64,
) -> TaskFuture<Result<u64, String>> {
    Box::pin(worker(move || {
        #[cfg(unix)]
        {
            use rustv::rv__LogEntry as Entry;
            use std::fs::{self, File};
            let dir = log.parent().ok_or("log file needs a parent directory")?;
            super::local_socket::private_directory(dir).map_err(error)?;
            let lock = File::open(dir).map_err(error)?;
            lock.lock().map_err(error)?;
            let entry = match fs::symlink_metadata(&log) {
                Ok(m) if m.is_file() => Entry::v_Regular(m.len()),
                Ok(_) => Entry::v_Other,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Entry::v_Absent,
                Err(e) => return Err(error(e)),
            };
            rustv::rv_background_self(
                entry,
                rotate_bytes,
                || {
                    let mut backup = log.as_os_str().to_owned();
                    backup.push(".1");
                    fs::rename(&log, backup).map_err(error)
                },
                || launch_detached(&arguments, &log),
            )
        }
        #[cfg(not(unix))]
        {
            let _ = (arguments, log, rotate_bytes);
            Err("detached self invocation requires Linux".into())
        }
    }))
}

#[cfg(unix)]
fn launch_detached(arguments: &RvList<PathBuf>, log: &std::path::Path) -> Result<u64, String> {
    use std::fs::{OpenOptions, Permissions};
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
    use std::os::unix::process::CommandExt;

    let output = OpenOptions::new()
        .create(true)
        .append(true)
        .mode(0o600)
        .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits() as i32)
        .open(log)
        .map_err(error)?;
    if !output.metadata().map_err(error)?.is_file() {
        return Err("expected a regular log file".into());
    }
    output
        .set_permissions(Permissions::from_mode(0o600))
        .map_err(error)?;
    let plan = rustv::rv_start_self(current_program(), native_paths(arguments.clone()))?;
    let streams = [
        Stdio::from(output.try_clone().map_err(error)?),
        output.into(),
    ];
    let mut child = command(plan, streams)?;
    // setsid is async-signal-safe and performs no allocations.
    unsafe {
        child.pre_exec(|| rustix::process::setsid().map(|_| ()).map_err(Into::into));
    }
    let mut launched = child.spawn().map_err(error)?;
    let pid = u64::from(launched.id());
    std::thread::spawn(move || {
        let _ = launched.wait();
    });
    Ok(pid)
}

pub async fn rv_executable() -> Result<PathBuf, String> {
    current_program()
}
pub struct LineChild {
    child: std::process::Child,
    stdout: std::io::BufReader<std::process::ChildStdout>,
    stdin: Option<std::process::ChildStdin>,
}
impl Drop for LineChild {
    fn drop(&mut self) {
        self.stdin.take();
        if matches!(self.child.try_wait(), Ok(None)) {
            let _ = self.child.kill();
        }
        let _ = self.child.wait();
    }
}
pub type Duplex = std::sync::Arc<std::sync::Mutex<LineChild>>;
pub fn rv_pipe_self(args: RvList<PathBuf>) -> TaskFuture<Result<Duplex, String>> {
    Box::pin(worker(move || {
        let plan = rustv::rv_pipe_self(current_program(), native_paths(args))?;
        let mut child = command(plan, [])?.spawn().map_err(error)?;
        let stdin = child.stdin.take();
        let stdout =
            std::io::BufReader::new(child.stdout.take().ok_or("failed to open child output")?);
        Ok(std::sync::Arc::new(std::sync::Mutex::new(LineChild {
            child,
            stdin,
            stdout,
        })))
    }))
}
pub fn rv_pipe_write(job: Duplex, line: String) -> TaskFuture<Result<(), String>> {
    Box::pin(worker(move || {
        let mut job = job.lock().map_err(error)?;
        let stdin = job.stdin.as_mut().ok_or("child stdin closed")?;
        rustv::rv_pipe_write(line, |message| {
            stdin
                .write_all(message.as_bytes())
                .and_then(|_| stdin.flush())
                .map_err(error)
        })
    }))
}

pub fn rv_pipe_read(job: Duplex) -> TaskFuture<Result<Option<String>, String>> {
    Box::pin(worker(move || {
        let mut line = String::new();
        job.lock()
            .map_err(error)?
            .stdout
            .read_line(&mut line)
            .map_err(error)?;
        rustv::rv_pipe_read(line)
    }))
}

pub fn rv_pipe_wait(job: Duplex) -> TaskFuture<Result<bool, String>> {
    Box::pin(worker(move || {
        let mut job = job.lock().map_err(error)?;
        let LineChild { child, stdin, .. } = &mut *job;
        rustv::rv_pipe_wait(
            || {
                stdin.take();
            },
            || child.wait().map(|s| s.success()).map_err(error),
        )
    }))
}
