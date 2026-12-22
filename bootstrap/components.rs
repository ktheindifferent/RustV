// SPDX-License-Identifier: GPL-3.0-only
//! Optional native-host libraries. The installed SDK pins both the archive
//! and its inventory. Neither the download nor the offline folder supplies
//! the expected digest. Publish each component by directory rename.
use super::{driver_path, launch::Work, Result};
use sha2::{Digest, Sha256};
use std::{ffi::OsString, fs, io, path::Path, process::Command};

const USAGE: &str =
    "usage: rustv sdk list | rustv sdk add NAME [--from DIRECTORY] | rustv sdk verify NAME (lantern, http, console)";
const RELEASES: &str = "https://github.com/ktheindifferent/RustV/releases/download";

struct Component {
    name: &'static str,
    title: &'static str,
    description: &'static str,
    required: &'static [&'static str],
    hint: &'static str,
}

const COMPONENTS: &[Component] = &[
    Component {
        name: "lantern",
        title: "Lantern",
        description: "Native windows, audio, previews and compiled WebAssembly",
        required: &[
            "lantern-engine/librustv_visual.rlib",
            "lantern-web/lib/librustv_web.rlib",
            "lantern-web/player.html",
        ],
        hint: "Try rustv play --native or rustv package --compiled",
    },
    Component {
        name: "console",
        title: "Console WebAssembly",
        description: "Compile text programs to HTML and WebAssembly",
        required: &["lib/librustv_web.rlib", "player.html", "VERSION"],
        hint: "Try rustv web --console main.rv -o report.html",
    },
    Component {
        name: "http",
        title: "HTTP",
        description: "HTTP and HTTPS client for native applications",
        required: &["librustv_http.rlib", "VERSION"],
        hint: "Import the client with use std http;",
    },
];

fn digest(path: &Path) -> Result<String> {
    let mut hasher = Sha256::new();
    let mut input = fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    io::copy(&mut input, &mut hasher).map_err(|e| e.to_string())?;
    Ok(format!("{:x}", hasher.finalize()))
}

fn read(path: &Path) -> Result<String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn verify(folder: &Path, inventory: &str, component: &Component) -> Result<()> {
    let label = component.title;
    let mut expected = std::collections::BTreeMap::new();
    for line in inventory.lines() {
        let (hash, name) = line
            .split_once("  ")
            .ok_or_else(|| format!("invalid {label} inventory"))?;
        if hash.len() != 64
            || !hash.bytes().all(|c| c.is_ascii_hexdigit())
            || expected.insert(name, hash).is_some()
        {
            return Err(format!("invalid {label} inventory"));
        }
    }
    for &file in component.required {
        if !expected.contains_key(file) {
            return Err(format!("missing {file} from {label} inventory"));
        }
    }
    let mut dirs = vec![folder.to_owned()];
    while let Some(dir) = dirs.pop() {
        if !dir.symlink_metadata().is_ok_and(|m| m.is_dir()) {
            return Err(format!("missing {label} directory {}", dir.display()));
        }
        for entry in fs::read_dir(&dir).map_err(|e| e.to_string())? {
            let path = entry.map_err(|e| e.to_string())?.path();
            let kind = path.symlink_metadata().map_err(|e| e.to_string())?;
            if kind.is_dir() {
                dirs.push(path);
                continue;
            }
            let name = path
                .strip_prefix(folder)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            if !kind.is_file() || expected.remove(name.as_str()) != Some(digest(&path)?.as_str()) {
                return Err(format!("unexpected or damaged {label} file {name}"));
            }
        }
    }
    if let Some(name) = expected.keys().next() {
        return Err(format!("missing {label} file {name}"));
    }
    Ok(())
}

pub(super) fn run(args: &[OsString]) -> Result<()> {
    let components = driver_path()?.with_file_name("components");
    if args.len() == 1 && args[0] == "list" {
        for component in COMPONENTS {
            let name = component.name;
            let state = if components.join(name).is_dir() {
                "installed"
            } else if components.join(format!("{name}.sha256")).is_file() {
                "available"
            } else {
                "unavailable in this kit"
            };
            println!("{name}  {state}  {}", component.description);
        }
        return Ok(());
    }
    let (key, from) = match args {
        [verb, key] if verb == "add" || verb == "verify" => (key, None),
        [verb, key, flag, source] if verb == "add" && flag == "--from" && !source.is_empty() => {
            (key, Some(Path::new(source)))
        }
        _ => return Err(USAGE.into()),
    };
    let component = COMPONENTS.iter().find(|c| key == c.name).ok_or(USAGE)?;
    let key = component.name;
    let label = component.title;
    let installed = components.join(key);
    let manifest = components.join(format!("{key}.sha256"));
    if !manifest.is_file() {
        return Err(format!(
            "this SDK has no matching {label} component. Use a native-host RustV release kit"
        ));
    }
    let info = read(&manifest)?;
    let (pin, inventory) = info
        .split_once('\n')
        .ok_or_else(|| format!("incomplete {label} component manifest"))?;
    let (expected, name) = pin
        .split_once("  ")
        .ok_or_else(|| format!("missing {label} archive name"))?;
    if !name.starts_with("rustv-")
        || !name.ends_with(&format!("-{key}.tar.gz"))
        || !name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'.' | b'_'))
    {
        return Err(format!("invalid {label} archive name"));
    }
    if installed.symlink_metadata().is_ok() || args[0] == "verify" {
        verify(&installed, inventory, component)?;
        println!(
            "Verified installed {label} libraries for {}",
            env!("RUSTV_PORTABLE_HOST")
        );
        return Ok(());
    }
    let work = Work::new(&components)?;
    let archive = work.0.join("package.tar.gz");
    if let Some(folder) = from {
        fs::copy(folder.join(name), &archive).map_err(|e| format!("cannot copy {name}: {e}"))?;
    } else {
        let version = include_str!("../VERSION").trim();
        if version.ends_with("-dev") {
            return Err(format!(
                "development SDKs need rustv sdk add {key} --from DIRECTORY"
            ));
        }
        let curl = if cfg!(windows) { "curl.exe" } else { "curl" };
        let status = Command::new(curl)
            .args([
                "-q",
                "--proto",
                "=https",
                "--proto-redir",
                "=https",
                "--tlsv1.2",
                "--fail",
                "--location",
                "--show-error",
                "--retry",
                "2",
                "--connect-timeout",
                "30",
                "--max-time",
                "1200",
                "--output",
            ])
            .arg(&archive)
            .arg(format!("{RELEASES}/v{version}/{name}"))
            .status()
            .map_err(|e| format!("cannot download with {curl}: {e}. Try --from DIRECTORY"))?;
        if !status.success() {
            return Err(format!("could not download {name} for RustV {version}"));
        }
    }
    if digest(&archive)? != expected {
        return Err(format!(
            "SHA-256 mismatch for {name}. This SDK requires its exact matching component"
        ));
    }
    // Only the authenticated, release-built archive reaches the extractor.
    let extract = work.0.join("staged");
    fs::create_dir(&extract).map_err(|e| e.to_string())?;
    let tar = if cfg!(windows) { "tar.exe" } else { "tar" };
    let status = Command::new(tar)
        .env_remove("TAR_OPTIONS")
        .args(["-xzf"])
        .arg(&archive)
        .arg("-C")
        .arg(&extract)
        .status()
        .map_err(|e| format!("cannot unpack with {tar}: {e}"))?;
    if !status.success() {
        return Err(format!("could not extract {label} component"));
    }
    verify(&extract, inventory, component)?;
    fs::rename(&extract, &installed).map_err(|e| format!("cannot install {label}: {e}"))?;
    println!("Installed {label}. {}", component.hint);
    Ok(())
}
