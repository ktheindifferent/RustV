// SPDX-License-Identifier: GPL-3.0-only
//! The native SDK helper handles ZIP, checksums and lossless TOML edits.
//! The driver selects package contents and publishes verified results.
use super::manifest;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{Cursor, Read, Write};
use std::path::Path;
use zip::{write::SimpleFileOptions, CompressionMethod, DateTime, ZipArchive, ZipWriter};

type Result<T> = std::result::Result<T, String>;
const FILES: usize = 4096;
const BYTES: u64 = 128 << 20;
const MAX_ZIP: u64 = BYTES + (4 << 20);
const HEADER: &str = "RustV library v1 SHA256 ";
const SUMS: &str = "SHA256SUMS";

fn error(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn name_ok(name: &str) -> bool {
    name.len() <= 240
        && !name.contains(['\\', ':', '"', '*', '?', '<', '>', '|'])
        && !name.chars().any(char::is_control)
        && name.split('/').all(|part| {
            let stub = part
                .split('.')
                .next()
                .unwrap()
                .trim_end()
                .to_ascii_lowercase();
            !part.is_empty()
                && !part.ends_with(['.', ' '])
                && !matches!(
                    stub.as_str(),
                    "con" | "prn" | "aux" | "nul" | "conin$" | "conout$"
                )
                && !matches!(
                    stub.as_bytes(),
                    [b'c', b'o', b'm', b'0'..=b'9'] | [b'l', b'p', b't', b'0'..=b'9']
                )
        })
}

fn validate(name: &str, seen: &mut BTreeSet<String>) -> Result<()> {
    if !name_ok(name) || !seen.insert(name.to_lowercase()) {
        return Err(format!("invalid or duplicate archive path {name:?}"));
    }
    if seen.len() > FILES {
        return Err("library exceeds 4096 files".into());
    }
    Ok(())
}

fn contents(
    root: &Path,
    folder: &Path,
    files: &mut BTreeMap<String, std::path::PathBuf>,
) -> Result<()> {
    for entry in fs::read_dir(folder).map_err(error)? {
        let entry = entry.map_err(error)?;
        let path = entry.path();
        let name = path
            .strip_prefix(root)
            .map_err(error)?
            .to_str()
            .ok_or("archive paths must be UTF-8")?
            .replace(std::path::MAIN_SEPARATOR, "/");
        if !name_ok(&name) {
            return Err(format!("invalid archive path {name:?}"));
        }
        let kind = entry.file_type().map_err(error)?;
        if kind.is_dir() {
            contents(root, &path, files)?;
        } else if kind.is_file() {
            if files.len() >= FILES - 1 {
                return Err("library exceeds 4096 files".into());
            }
            files.insert(name, path);
        } else {
            return Err(format!("expected a regular archive file {name}"));
        }
    }
    Ok(())
}

fn bounded(reader: impl Read, remaining: &mut u64) -> Result<Vec<u8>> {
    let mut data = Vec::new();
    reader
        .take(*remaining + 1)
        .read_to_end(&mut data)
        .map_err(error)?;
    *remaining = remaining
        .checked_sub(data.len() as u64)
        .ok_or("archive size limit exceeded")?;
    Ok(data)
}

fn add(writer: &mut ZipWriter<Cursor<Vec<u8>>>, name: &str, data: &[u8], mode: u32) -> Result<()> {
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .system(zip::System::Unix)
        .unix_permissions(mode)
        .last_modified_time(DateTime::default());
    writer.start_file(name, options).map_err(error)?;
    writer.write_all(data).map_err(error)
}

fn pack(root: &Path, output: &Path) -> Result<String> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    writer
        .set_comment(format!("{HEADER}{}", "0".repeat(64)))
        .map_err(error)?;
    let mut files = BTreeMap::new();
    contents(root, root, &mut files)?;
    let mut seen = BTreeSet::new();
    let mut remaining = BYTES;
    let mut sums = String::new();
    for (name, path) in files {
        validate(&name, &mut seen)?;
        let data = bounded(File::open(path).map_err(error)?, &mut remaining)?;
        sums.push_str(&format!("{}  {name}\n", digest(&data)));
        add(&mut writer, &name, &data, 0o644)?;
    }
    validate(SUMS, &mut seen)?;
    if sums.len() as u64 > remaining {
        return Err("archive size limit exceeded".into());
    }
    add(&mut writer, SUMS, sums.as_bytes(), 0o644)?;
    let mut archive = writer.finish().map_err(error)?.into_inner();
    // Cover the entire ZIP including metadata and the format marker.
    let split = archive.len() - 64;
    let hash = digest(&archive[..split]);
    archive[split..].copy_from_slice(hash.as_bytes());
    let mut file = File::create_new(output).map_err(error)?;
    file.write_all(&archive).map_err(error)?;
    Ok(digest(&archive))
}

// Reject paths leaving the extracted project *before* the driver starts
// resolving manifests. Every edge names a sibling in this archive.
fn check_manifest(data: &[u8]) -> Result<()> {
    if data.len() > 65536 {
        return Err("library manifest exceeds 64 KiB".into());
    }
    let text = std::str::from_utf8(data).map_err(error)?;
    manifest::parse(text)?;
    let table = text.parse::<toml::Table>().map_err(error)?;
    let package = table
        .get("package")
        .and_then(toml::Value::as_table)
        .ok_or("missing package")?;
    if !["name", "entry", "sources"]
        .iter()
        .all(|key| package.contains_key(*key))
    {
        return Err("expected a complete library manifest".into());
    }
    if let Some(deps) = table.get("dependencies").and_then(toml::Value::as_table) {
        for path in deps.values() {
            let name = path
                .as_str()
                .and_then(|p| p.strip_prefix("../dep-"))
                .ok_or("dependency must stay inside the archive")?;
            if name.len() != 4 || !name.bytes().all(|c| c.is_ascii_digit()) {
                return Err("invalid archived dependency".into());
            }
        }
    }
    Ok(())
}

fn unpack(input: &Path, root: &Path, expected: Option<&str>) -> Result<String> {
    let mut budget = MAX_ZIP;
    let file = File::open(input).map_err(error)?;
    if !file.metadata().map_err(error)?.is_file() {
        return Err("expected a library ZIP file".into());
    }
    let data = bounded(file, &mut budget)?;
    let actual = digest(&data);
    if expected.is_some_and(|pin| !pin.eq_ignore_ascii_case(&actual)) {
        return Err("library SHA-256 does not match the supplied digest".into());
    }
    let split = data
        .len()
        .checked_sub(64)
        .ok_or("incomplete library archive")?;
    let comment = format!("{HEADER}{}", digest(&data[..split]));
    if !data.ends_with(comment.as_bytes()) {
        return Err("invalid RustV library version or ZIP checksum mismatch".into());
    }
    let mut archive = ZipArchive::new(Cursor::new(&data)).map_err(error)?;
    if archive.offset() != 0
        || archive.len() > FILES
        || archive.comment() != comment.as_bytes()
        || archive.has_overlapping_files().map_err(error)?
    {
        return Err("invalid library ZIP layout".into());
    }
    let mut seen = BTreeSet::new();
    let mut files = BTreeMap::new();
    let mut remaining = BYTES;
    for i in 0..archive.len() {
        let mut file = archive.by_index(i).map_err(error)?;
        let name = std::str::from_utf8(file.name_raw())
            .map_err(error)?
            .to_owned();
        validate(&name, &mut seen)?;
        if file.name().map_err(error)? != name
            || !file.is_file()
            || file.encrypted()
            || file
                .unix_mode()
                .is_some_and(|mode| !matches!(mode & 0o170000, 0 | 0o100000))
            || file.size() > remaining
        {
            return Err(format!("expected a bounded regular file {name}"));
        }
        let bytes = bounded(&mut file, &mut remaining)?;
        if bytes.len() as u64 != file.size() {
            return Err(format!("invalid size of {name}"));
        }
        if name != SUMS {
            let (directory, relative) = name.split_once('/').ok_or("missing package directory")?;
            if directory != "package"
                && !directory
                    .strip_prefix("dep-")
                    .is_some_and(|n| n.len() == 4 && n.bytes().all(|b| b.is_ascii_digit()))
            {
                return Err(format!("invalid library directory {directory}"));
            }
            if relative.eq_ignore_ascii_case("RustV.toml") {
                if relative != "RustV.toml" {
                    return Err("invalid manifest name".into());
                }
                check_manifest(&bytes)?;
            }
        }
        files.insert(name, bytes);
    }
    let sums = files.remove(SUMS).ok_or("missing SHA256SUMS")?;
    let mut verified = String::new();
    for (name, bytes) in &files {
        verified.push_str(&format!("{}  {name}\n", digest(bytes)));
    }
    if verified.as_bytes() != sums {
        return Err("library contents differ from SHA256SUMS".into());
    }
    if !files.contains_key("package/RustV.toml") || !files.contains_key("package/RustV.lock") {
        return Err("missing library manifest or lockfile".into());
    }
    // Extract only regular files into a new directory under private staging.
    // Never invoke a system unzip command or restore ZIP metadata.
    fs::create_dir(root).map_err(error)?;
    for (name, bytes) in files {
        let path = root.join(name);
        fs::create_dir_all(path.parent().unwrap()).map_err(error)?;
        File::create_new(path)
            .and_then(|mut f| f.write_all(&bytes))
            .map_err(error)?;
    }
    File::create_new(root.join(SUMS))
        .and_then(|mut f| f.write_all(&sums))
        .map_err(error)?;
    Ok(actual)
}

fn attach(path: &Path, key: &str, target: &str, replace: bool) -> Result<()> {
    use toml_edit::{value, DocumentMut, Item, Table};
    if !manifest::package_name(key) {
        return Err("invalid dependency key".into());
    }
    let raw = fs::read_to_string(path).map_err(error)?;
    let mut document = raw.parse::<DocumentMut>().map_err(error)?;
    let deps = document
        .entry("dependencies")
        .or_insert(Item::Table(Table::new()))
        .as_table_like_mut()
        .ok_or("expected a dependencies table")?;
    if let Some(item) = deps.get_mut(key) {
        if !replace {
            return Err(format!(
                "dependency {key} already exists. Use --as NAME or --replace"
            ));
        }
        if let Some(table) = item.as_table_like_mut() {
            table.insert("path", value(target));
        } else {
            *item = value(target);
        }
    } else {
        deps.insert(key, value(target));
    }
    let text = document.to_string();
    manifest::parse(&text)?;
    print!("{text}");
    Ok(())
}

pub fn run(args: &[OsString]) -> Result<()> {
    let string = |i: usize| {
        args[i]
            .to_str()
            .ok_or_else(|| "expected UTF-8 archive option".to_owned())
    };
    let value = match args {
        [_, dir, out] if string(0)? == "pack" => pack(dir.as_ref(), out.as_ref())?,
        [_, file, dir, ..] if args.len() <= 4 && string(0)? == "unpack" => {
            let expected = if args.len() == 4 {
                Some(string(3)?)
            } else {
                None
            };
            unpack(file.as_ref(), dir.as_ref(), expected)?
        }
        [_, file, _, _, ..] if args.len() <= 5 && string(0)? == "attach" => {
            return attach(
                file.as_ref(),
                string(2)?,
                string(3)?,
                args.len() == 5 && string(4)? == "--replace",
            )
        }
        _ => return Err("expected archive pack, unpack or attach".into()),
    };
    println!("{value}");
    Ok(())
}
