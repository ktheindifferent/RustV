// SPDX-License-Identifier: GPL-3.0-only
//! Stage the driver, project and catalog for a RustV console session.
use super::{driver_path, json::quote, launch::Work, lockfile, lsp, run_args, workspace, Result};
use std::{env, ffi::OsString, fs, path::Path, process::Command};

pub(super) const USAGE: &str = "rustv console [--locked] [LIBRARY]";
const SOURCE: &str = concat!(
    include_str!("../tools/console.rv"),
    "\n",
    include_str!("../compiler/scanner.rv"),
    "\n",
    include_str!("../compiler/integers.rv"),
    "\n",
    include_str!("../compiler/names.rv"),
    "\n",
    include_str!("../compiler/fields.rv"),
);

fn write(path: &Path, contents: &str) -> Result<()> {
    fs::write(path, contents).map_err(|e| format!("cannot prepare console {}: {e}", path.display()))
}

pub(super) fn run(options: &[OsString]) -> Result<()> {
    if options.iter().any(|a| a == "--help" || a == "-h") {
        println!(
            "{USAGE}\nOpen a native session. Use :help for commands and :run to execute code."
        );
        return Ok(());
    }
    let mut args = options.to_vec();
    let locked = super::watch::take(&mut args, "--locked");
    if args.len() > 1 || args.iter().any(|s| s.as_encoded_bytes().starts_with(b"-")) {
        return Err(USAGE.into());
    }
    let library = match args.as_slice() {
        [] if !locked => None,
        [_] => {
            let project = workspace::resolve(options)?.ok_or("expected a local library project")?;
            Some(project)
        }
        _ => return Err(USAGE.into()),
    };
    let mut tests = env::current_dir().map_err(|e| e.to_string())?;
    let mut work = Work::new(&env::temp_dir())?;
    if let Some(lib) = &library {
        tests = lib.entry.canonicalize().map_err(|e| e.to_string())?;
        tests.pop();
        // Local dependencies use relative paths, including on Windows.
        if lockfile::relative(&work.0.canonicalize().map_err(|e| e.to_string())?, &tests).is_err() {
            work = Work::new(&tests)?;
        }
    }
    let client = work.0.join("client");
    fs::create_dir(&client).map_err(|e| e.to_string())?;
    let mut manifest = String::from("[package]\nname = \"console-client\"\n");
    let mut api = r#"{"project":"","modules":{},"items":[]}"#.to_owned();
    if let Some(project) = library {
        let root = project.root.canonicalize().map_err(|e| e.to_string())?;
        let relative =
            lockfile::relative(&client.canonicalize().map_err(|e| e.to_string())?, &root)?;
        manifest.push_str(&format!("[dependencies]\nsubject = {}\n", quote(&relative)));
        api = lsp::snapshot(options)?;
    }
    write(&client.join("RustV.toml"), &manifest)?;
    write(&client.join("main.rv"), "fn main() {}\n")?;
    // Lock the library itself as well as its dependencies. A live session
    // must not silently load a changed definition for an earlier value.
    let project = workspace::Project::load(&client)?;
    write(&client.join(lockfile::NAME), &lockfile::contents(&project)?)?;
    write(&work.0.join("library.json"), &api)?;
    write(&work.0.join("standard.json"), &lsp::console_signatures())?;

    let source = work.0.join("session.rv");
    let program = work.0.join(format!("session{}", env::consts::EXE_SUFFIX));
    let evaluator = work.0.join(format!("evaluate{}", env::consts::EXE_SUFFIX));
    write(&source, SOURCE)?;
    run_args(
        vec![
            "build".into(),
            "--sdk-only".into(),
            source.into_os_string(),
            "-o".into(),
            program.clone().into_os_string(),
        ],
        None,
    )?;
    let status = Command::new(program)
        .arg(driver_path()?)
        .arg(&work.0)
        .arg(evaluator)
        .arg(tests)
        .status()
        .map_err(|e| format!("cannot start console: {e}"))?;
    if !status.success() {
        return Err(format!("console exited with {status}"));
    }
    Ok(())
}
