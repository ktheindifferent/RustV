// SPDX-License-Identifier: GPL-3.0-only
#![forbid(unsafe_code)]
mod metadata;
#[allow(dead_code)]
mod shard;
use rustv_modules::encoding::Sha1;
use rustv_std::{prelude::TaskFuture, worker};
use std::path::PathBuf;

#[derive(Clone)]
pub struct Stats {
    pub p_shards: u64,
    pub p_rows: u64,
    pub p_bytes: u64,
    pub p_superseded: u64,
    pub p_rewritten: u64,
    pub p_removed: u64,
}
pub fn pack(root: PathBuf, target: u64, remove_inputs: bool) -> TaskFuture<Result<Stats, String>> {
    Box::pin(worker(move || {
        let stats = shard::shard_parquet_directory(
            &root,
            shard::ShardOptions {
                target_bytes: target,
                remove_inputs,
            },
        )?;
        Ok(Stats {
            p_shards: stats.shards_written as u64,
            p_rows: stats.rows_written as u64,
            p_bytes: stats.output_bytes,
            p_superseded: stats.rows_superseded as u64,
            p_rewritten: stats.parts_rewritten as u64,
            p_removed: stats.input_files_removed as u64,
        })
    }))
}
pub type Index = std::sync::Arc<shard::VerifiedShardIndex>;
pub fn index(root: PathBuf) -> TaskFuture<Result<Index, String>> {
    Box::pin(worker(move || {
        shard::load_verified_shard_index(&root).map(Index::new)
    }))
}
pub fn index_len(index: Index) -> u64 {
    index.len() as u64
}
pub fn contains(index: Index, fingerprint: String) -> Result<bool, String> {
    Ok(index.revalidate_export(&fingerprint)?.is_some())
}
pub fn packed_path(index: Index, fingerprint: String) -> Result<Option<PathBuf>, String> {
    Ok(index.revalidate_export(&fingerprint)?.map(PathBuf::from))
}
pub use shard::PathIdentity as FileStamp;
pub fn file_stamp(path: PathBuf) -> Result<FileStamp, String> {
    shard::path_identity(&path, "resume file")
}
pub fn stamp_size(stamp: FileStamp) -> u64 {
    stamp.size()
}
pub fn path_absent(path: PathBuf) -> Result<bool, String> {
    match std::fs::symlink_metadata(&path) {
        Ok(_) => Ok(false),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(true),
        Err(e) => Err(format!("cannot inspect {}: {e}", path.display())),
    }
}
pub fn packed_candidate(
    index: Index,
    source: String,
    provider: String,
    account: String,
    repo: String,
    profile: String,
) -> bool {
    index.has_stable_export_candidate(&source, &provider, &account, &repo, &profile)
}
pub fn stable_part(
    index: Index,
    source: String,
    provider: String,
    account: String,
    repo: String,
    profile: String,
    commit: String,
) -> Result<Option<PathBuf>, String> {
    Ok(index
        .revalidate_stable_export(&source, &provider, &account, &repo, &profile, &commit)?
        .map(PathBuf::from))
}
pub fn exclude(
    root: PathBuf,
    file: PathBuf,
    source: String,
    provider: String,
    source_name: String,
    repo_path: String,
    packed: bool,
) -> TaskFuture<Result<Stats, String>> {
    Box::pin(worker(move || {
        let key = shard::ShardRepositoryKey {
            source,
            provider,
            source_name,
            repo_path,
        };
        shard::retire_loose(&root, &file, &key)?;
        let stats = if packed {
            shard::retire_repository_rows(&root, &[key])?
        } else {
            Default::default()
        };
        Ok(retirement_stats(stats))
    }))
}

fn retirement_stats(stats: shard::ShardRetireStats) -> Stats {
    Stats {
        p_shards: stats.shards_written as u64,
        p_rows: 0,
        p_bytes: stats.output_bytes,
        p_superseded: stats.rows_superseded as u64,
        p_rewritten: stats.parts_rewritten as u64,
        p_removed: 0,
    }
}

/// Rewrite a shared shard only once when a sync batch excludes multiple rows.
/// This never removes loose outputs, which must be verified separately.
pub fn retire_packed(
    root: PathBuf,
    source: String,
    provider: String,
    source_name: String,
    names: rustv_std::RvList<String>,
) -> TaskFuture<Result<Stats, String>> {
    Box::pin(worker(move || {
        let keys = names
            .elements()
            .map(|repo_path| shard::ShardRepositoryKey {
                source: source.clone(),
                provider: provider.clone(),
                source_name: source_name.clone(),
                repo_path,
            })
            .collect::<Vec<_>>();
        shard::retire_repository_rows(&root, &keys).map(retirement_stats)
    }))
}

pub fn has_inputs(root: PathBuf) -> TaskFuture<Result<bool, String>> {
    Box::pin(worker(move || shard::has_loose_parquet_files(&root)))
}

mod binary;
pub fn binary_allowed(path: String) -> bool {
    binary::binary_synopsis_allowed_path(&path)
}
#[derive(Clone)]
pub struct BinaryText {
    pub p_content: String,
    pub p_language: String,
}
pub fn raw_binary_summary(
    path: String,
    oid: String,
    data: std::sync::Arc<[u8]>,
    format_hint: String,
) -> TaskFuture<Result<String, String>> {
    Box::pin(worker(move || {
        rustv_std::block_on(binary::synopsis::rv_binary_synopsis(path, oid, data, format_hint))
    }))
}
pub fn summarize(
    path: String,
    oid: String,
    data: std::sync::Arc<[u8]>,
    source_language: String,
) -> TaskFuture<Option<BinaryText>> {
    Box::pin(worker(move || {
        if data.len() > 64 * 1024 * 1024 || binary::is_git_lfs_pointer(&data) {
            return None;
        }
        let (p_content, p_language) = match binary::decode_utf16_training_text(data.clone()) {
            Some((decoded, encoding)) => (
                decoded,
                if source_language.is_empty() {
                    format!("{encoding} text")
                } else {
                    source_language
                },
            ),
            None => {
                let hint = rustv_std::block_on(binary::training_text::rv_binary_format_hint(path.clone(), data.clone()));
                let content = rustv_std::block_on(binary::synopsis::rv_binary_synopsis(
                    path, oid, data, hint.clone(),
                )).ok()?;
                let language = rustv_std::block_on(binary::training_text::rv_binary_synopsis_language(hint));
                (content, language)
            }
        };
        Some(BinaryText {
            p_content,
            p_language,
        })
    }))
}

mod receipt_json;
#[allow(dead_code)]
mod filter_receipt;
mod research;
mod research_policy;
use filter_receipt::FilteredReceipt;
pub use filter_receipt::FilteredReceiptIdentity as Identity;
pub use research::{filtered_message, text_rules};
use research::{ResearchDisposition, ResearchPolicy};

/// Keep the scanner's original finding order for user-facing diagnostics.
/// The durable receipt separately normalizes findings for its canonical hash.
#[derive(Clone)]
pub struct Receipt {
    persisted: FilteredReceipt,
    disposition: ResearchDisposition,
}
pub fn profile(base: String, minimum: u64, dangerous: bool) -> String {
    ResearchPolicy {
        minimum_retained_bytes: minimum,
        filter_dangerous_repositories: dangerous,
    }
    .effective_profile(&base)
}
pub fn identity(
    source: String,
    provider: String,
    source_name: String,
    repo: String,
    commit: String,
    profile: String,
) -> Result<Identity, String> {
    Identity::new(source, provider, source_name, repo, commit, profile)
}
pub fn evaluate(
    identity: Identity,
    bytes: u64,
    minimum: u64,
    dangerous: bool,
    paths: rustv_std::RvList<String>,
    contents: rustv_std::RvList<String>,
) -> TaskFuture<Result<Option<Receipt>, String>> {
    Box::pin(worker(move || {
        if paths.len() != contents.len() {
            return Err("inconsistent training text".into());
        }
        let result = rustv_std::block_on(research::evaluate_training_text(
            bytes, minimum, dangerous, paths, contents,
        ));
        let receipt = FilteredReceipt::from_research_disposition(identity, bytes, &result)?;
        Ok(receipt.map(|persisted| Receipt {
            persisted,
            disposition: result,
        }))
    }))
}
// The public Rust consumer adapter transports this typed result from RustV.
fn disposition_value(result: ResearchDisposition) -> rustv_modules::json::Value {
    use receipt_json::records::{rv_Finding, rv_reason};
    use rustv_std::RvList;
    let (minimum, matches) = match result {
        ResearchDisposition::Retain => (None, None),
        ResearchDisposition::TooSmall { retained_bytes, minimum_bytes } => {
            (Some((retained_bytes, minimum_bytes)), None)
        }
        ResearchDisposition::Dangerous(findings) => {
            let entries = findings.into_iter()
                .map(|f| rv_Finding { p_path: f.path, p_rule_ids: RvList::from_vec(f.rule_ids) })
                .collect();
            (None, Some(RvList::from_vec(entries)))
        }
    };
    rustv_std::block_on(rv_reason(minimum, matches))
        .expect("research disposition fields encode as JSON")
}
pub fn filtered_value(receipt: Receipt) -> rustv_modules::json::Value {
    let profile = receipt.persisted.identity().research_profile().to_owned();
    let reason = disposition_value(receipt.disposition);
    rustv_std::block_on(receipt_json::records::rv_filtered(profile, reason))
        .expect("research profile encodes as JSON")
}
pub fn shard_request(root: PathBuf, op: String, body: String) -> TaskFuture<Result<String, String>> {
    Box::pin(worker(move || shard::library_request(&root, &op, &body)))
}

pub fn scan_value(
    paths: rustv_std::RvList<String>,
    contents: rustv_std::RvList<String>,
) -> TaskFuture<Result<rustv_modules::json::Value, String>> {
    Box::pin(worker(move || {
        if paths.len() != contents.len() {
            return Err("inconsistent training text".into());
        }
        Ok(disposition_value(rustv_std::block_on(research::evaluate_training_text(
            0, 0, true, paths, contents,
        ))))
    }))
}
pub fn filtered_reason(receipt: Receipt) -> String {
    match receipt.persisted.outcome() {
        filter_receipt::FilteredOutcome::TooSmall { .. } => "too_small",
        filter_receipt::FilteredOutcome::Dangerous { .. } => "dangerous",
    }
    .to_owned()
}
pub fn filtered_description(receipt: Receipt) -> String {
    match receipt.disposition {
        ResearchDisposition::Dangerous(findings) => {
            format!("Dangerous {{ findings: {findings:?} }}")
        }
        disposition => format!("{disposition:?}"),
    }
}
pub fn remove_filtered_output(path: PathBuf) -> TaskFuture<Result<(), String>> {
    Box::pin(worker(move || {
        use std::{fs, io, path::Path};
        match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.is_file() => {
                fs::remove_file(&path).map_err(|e| {
                    format!(
                        "cannot remove filtered Parquet output {}: {e}",
                        path.display()
                    )
                })?;
                #[cfg(unix)]
                {
                    let parent = path
                        .parent()
                        .filter(|p| !p.as_os_str().is_empty())
                        .unwrap_or(Path::new("."));
                    fs::File::open(parent)
                        .and_then(|dir| dir.sync_all())
                        .map_err(|e| format!("cannot sync directory {}: {e}", parent.display()))?;
                }
                Ok(())
            }
            Ok(_) => Err(format!(
                "refusing to replace non-file Parquet output {}",
                path.display()
            )),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(format!(
                "cannot inspect filtered Parquet output {}: {e}",
                path.display()
            )),
        }
    }))
}
pub fn store_receipt(path: PathBuf, receipt: Receipt) -> TaskFuture<Result<(), String>> {
    Box::pin(worker(move || {
        filter_receipt::write_filtered_receipt_replace(&path, &receipt.persisted)
    }))
}
pub fn clear_receipt(
    path: PathBuf,
    source: String,
    provider: String,
    source_name: String,
    repo: String,
) -> TaskFuture<Result<(), String>> {
    Box::pin(worker(move || {
        match std::fs::symlink_metadata(&path) {
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(err) => return Err(err.to_string()),
            Ok(_) => {}
        }
        let receipt = filter_receipt::read_filtered_receipt(&path)?;
        let id = receipt.identity();
        if (id.source(), id.provider(), id.source_name(), id.repo_path())
            != (
                source.as_str(),
                provider.as_str(),
                source_name.as_str(),
                repo.as_str(),
            )
        {
            return Err("filtered receipt belongs to a different repository".into());
        }
        std::fs::remove_file(&path).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        std::fs::File::open(path.parent().ok_or("missing receipt directory")?)
            .and_then(|f| f.sync_all())
            .map_err(|e| e.to_string())?;
        Ok(())
    }))
}

mod checkout;
pub use checkout::{Checkout, check_export_cleanup, checkouts, remove_checkout, remove_exported};

pub fn verified_receipt(path: PathBuf, identity: Identity) -> TaskFuture<Result<bool, String>> {
    Box::pin(worker(move || {
        filter_receipt::load_verified_filtered_receipt(&path, &identity).map(|r| r.is_some())
    }))
}
pub fn receipt_commit_for_profile(
    path: PathBuf,
    profile: String,
) -> TaskFuture<Result<Option<String>, String>> {
    Box::pin(worker(move || {
        let receipt = filter_receipt::read_filtered_receipt(&path)?;
        let identity = receipt.identity();
        Ok((identity.research_profile() == profile).then(|| identity.commit_id().to_owned()))
    }))
}
pub fn logical(
    index: Index,
    source: String,
    provider: String,
    account: String,
    repo: String,
) -> bool {
    index.has_logical_repository(&source, &provider, &account, &repo)
}

mod advertisement;
pub use advertisement::{advertised_head, advertised_head_bytes};
