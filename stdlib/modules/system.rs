// SPDX-License-Identifier: GPL-3.0-only
//! Explicit desktop requests on a blocking worker. Programs supply text,
//! never the command or script that handles it.
use rustv_std::worker;
use std::{
    io,
    process::{Command, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

const TIMEOUT: Duration = Duration::from_secs(8);

// Use only one pipe at a time. Do not wait for a background clipboard
// owner to close inherited stdout after the foreground writer exits.
fn helper(
    mut command: Command,
    input: Option<String>,
    budget: u64,
    decode: impl FnOnce(std::sync::Arc<[u8]>) -> Result<String, String>,
) -> io::Result<String> {
    let mut child = command
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(if budget != 0 { Stdio::piped() } else { Stdio::null() })
        .stderr(Stdio::null())
        .spawn()?;
    let deadline = Instant::now() + TIMEOUT;
    let operation = || -> io::Result<String> {
        let (sender, receiver) = mpsc::sync_channel(1);
        let mut stdin = child.stdin.take();
        let stdout = child.stdout.take();
        thread::Builder::new()
            .name("rustv-desktop".into())
            .spawn(move || {
                let io = || -> io::Result<Vec<u8>> {
                    if let (Some(mut stream), Some(bytes)) = (stdin.take(), input) {
                        crate::io::write_buffer(&mut stream, bytes.as_bytes())?;
                    }
                    let mut bytes = Vec::new();
                    if let Some(out) = stdout {
                        crate::io::read_prefix(out, budget, &mut bytes)?;
                    }
                    Ok(bytes)
                };
                let _ = sender.send(io());
            })?;
        let output = receiver
            .recv_timeout(TIMEOUT)
            .map_err(|_| io::ErrorKind::TimedOut)??;
        // Decode before waiting. Oversized output can leave the child
        // blocked on the pipe. An error follows the same reap path as a timeout.
        let output = if budget == 0 {
            String::new()
        } else {
            decode(output.into()).map_err(io::Error::other)?
        };
        loop {
            if let Some(result) = child.try_wait()? {
                return if result.success() {
                    Ok(output)
                } else {
                    Err(io::Error::other(format!(
                        "desktop helper exited with {result}"
                    )))
                };
            }
            if Instant::now() >= deadline {
                return Err(io::ErrorKind::TimedOut.into());
            }
            thread::sleep(Duration::from_millis(10));
        }
    };
    let result = operation();
    if result.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    result
}

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
fn send(command: Command, input: Option<String>) -> io::Result<()> {
    helper(command, input, 0, |_| Ok(String::new())).map(drop)
}

#[cfg(target_os = "linux")]
fn notify(title: String, body: String) -> Result<(), String> {
    let plain = crate::json_scan::rustv::rv__notice_text(body);
    let mut command = Command::new("notify-send");
    command.args(["--app-name=RustV", "--", &title, &plain]);
    send(command, None)
        .map_err(|e| format!("notification via notify-send: {e}"))
}

#[cfg(target_os = "macos")]
fn notify(title: String, body: String) -> Result<(), String> {
    let mut command = Command::new("/usr/bin/osascript");
    command.args([
        "-e",
        "on run argv\ndisplay notification (item 2 of argv) with title (item 1 of argv)\nend run",
        "--",
        &title,
        &body,
    ]);
    send(command, None)
        .map_err(|e| format!("notification: {e}"))
}

#[cfg(windows)]
fn windows_helper(script: &str) -> Result<Command, String> {
    use std::os::windows::process::CommandExt;
    let root = std::env::var_os("SystemRoot").ok_or("missing Windows SystemRoot")?;
    let mut command = Command::new(
        std::path::PathBuf::from(root).join(r"System32\WindowsPowerShell\v1.0\powershell.exe"),
    );
    command.creation_flags(0x08000000); // CREATE_NO_WINDOW
    command.args(["-NoProfile", "-NonInteractive", "-STA", "-Command"]);
    command.arg(format!(
        "$ErrorActionPreference='Stop'\n[Console]::InputEncoding=[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)\nAdd-Type -AssemblyName System.Windows.Forms\n{script}"
    ));
    Ok(command)
}

#[cfg(windows)]
fn notify(title: String, body: String) -> Result<(), String> {
    let command = windows_helper(
        r"
Add-Type -AssemblyName System.Drawing
$note=[Console]::In.ReadToEnd() | ConvertFrom-Json
$icon=[Windows.Forms.NotifyIcon]::new()
try {
    $icon.Icon=[Drawing.SystemIcons]::Information
    $icon.Visible=$true
    $icon.ShowBalloonTip(2500,$note.title,$note.body,[Windows.Forms.ToolTipIcon]::Info)
    Start-Sleep -Milliseconds 2700
} finally { $icon.Dispose() }",
    )?;
    let data = crate::json_scan::rustv::rv__notice_json(title, body);
    send(command, Some(data))
        .map_err(|e| format!("notification: {e}"))
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn notify(_: String, _: String) -> Result<(), String> {
    Err("notifications unavailable on this target".into())
}

include!(concat!(env!("RUSTV_CORE_DIR"), "/system.rs"));

mod host {
    use super::*;
    use rustv::rv__Session as Session;

    pub(super) fn rv_session() -> Session {
        #[cfg(target_os = "linux")]
        {
            let active = |name: &str| std::env::var_os(name).is_some_and(|v| !v.is_empty());
            Session::v_Linux(active("WAYLAND_DISPLAY"), active("DISPLAY"))
        }
        #[cfg(target_os = "macos")]
        { Session::v_Mac }
        #[cfg(windows)]
        { Session::v_Windows }
        #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
        { Session::v_Other }
    }

    pub(super) fn rv_attempt(
        tool: rustv::rv__Helper,
        input: Option<String>,
        budget: u64,
        decode: impl Fn(std::sync::Arc<[u8]>) -> Result<String, String>,
    ) -> Result<Option<Result<String, String>>, String> {
        #[cfg(not(windows))]
        let command = {
            let mut command = Command::new(tool.p_program);
            command.args(tool.p_args.elements());
            #[cfg(target_os = "macos")]
            command.env("LC_ALL", "en_US.UTF-8");
            command
        };
        #[cfg(windows)]
        let command = {
            let _ = tool;
            windows_helper(if input.is_some() {
                r"$value=[Console]::In.ReadToEnd()
if ($value.Length) { [Windows.Forms.Clipboard]::SetText($value) }
else { [Windows.Forms.Clipboard]::Clear() }"
            } else {
                "[Console]::Write([Windows.Forms.Clipboard]::GetText())"
            })?
        };

        let output = helper(command, input, budget, decode);
        #[cfg(target_os = "linux")]
        if matches!(&output, Err(e) if e.kind() == io::ErrorKind::NotFound) {
            return Ok(None);
        }
        Ok(Some(output.map_err(|e| e.to_string())))
    }

    pub(super) fn rv_send_notice(title: String, body: String) -> Result<(), String> {
        notify(title, body)
    }
}

pub async fn rv_clipboard_text() -> Result<String, String> {
    worker(rustv::rv_clipboard_text).await
}

pub async fn rv_copy_text(value: String) -> Result<(), String> {
    worker(move || rustv::rv_copy_text(value)).await
}

pub async fn rv_notify(title: String, body: String) -> Result<(), String> {
    worker(move || rustv::rv_notify(title, body)).await
}
