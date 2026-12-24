//! Read the index and worktree through libgit2, with a caller-selected output bound.
use super::{open_repository, rustv, worker, RvList, TaskFuture};
use git2::{Repository, Status};
use std::{collections::BTreeMap, path::PathBuf};

pub type StatusPath = rustv::rv_StatusPath;

#[derive(Clone)]
pub struct StatusReport {
    pub p_branch: String,
    pub p_changes: RvList<StatusPath>,
    pub p_truncated: bool,
}

fn branch_line(repo: &Repository) -> Result<String, git2::Error> {
    let head = match repo.head() {
        Ok(head) => head,
        Err(error) if error.code() == git2::ErrorCode::UnbornBranch => {
            let symbolic = repo.find_reference("HEAD")?;
            let name = symbolic.symbolic_target()?.unwrap_or("HEAD");
            return Ok(rustv::rv__unborn_line(name.to_owned()));
        }
        Err(error) => return Err(error),
    };
    if !head.is_branch() {
        return Ok("HEAD (no branch)".into());
    }
    let line = head.shorthand()?.to_owned();
    let Ok(upstream) = repo.branch_upstream_name(head.name()?) else {
        return Ok(line);
    };
    let Ok(full_name) = upstream.as_str() else {
        return Ok("unknown branch".into());
    };
    let distance = match repo.find_reference(full_name) {
        Ok(target) => {
            let (ahead, behind) = repo
                .graph_ahead_behind(head.peel_to_commit()?.id(), target.peel_to_commit()?.id())?;
            Some((ahead as u64, behind as u64))
        }
        Err(error) if error.code() == git2::ErrorCode::NotFound => None,
        Err(error) => return Err(error),
    };
    Ok(rustv::rv__branch_line(line, full_name.to_owned(), distance))
}

fn conflict_codes(repo: &Repository) -> Result<BTreeMap<Vec<u8>, u8>, git2::Error> {
    let mut stages = BTreeMap::<Vec<u8>, u8>::new();
    for group in repo.index()?.conflicts()? {
        let group = group?;
        for (bit, entry) in [(1, group.ancestor), (2, group.our), (4, group.their)] {
            if let Some(entry) = entry {
                *stages.entry(entry.path).or_default() |= bit;
            }
        }
    }
    Ok(stages)
}

fn worktree_report(repo: &Repository, limit: u64) -> Result<StatusReport, git2::Error> {
    let branch = branch_line(repo)?;
    let mut options = git2::StatusOptions::new();
    let config = repo.config()?;
    let configured = config
        .get_string("status.renames")
        .or_else(|_| config.get_string("diff.renames"))
        .ok();
    let rename = rustv::rv__detect_renames(configured);
    options
        .include_untracked(true)
        .recurse_untracked_dirs(false)
        .include_ignored(false)
        .renames_head_to_index(rename)
        .no_refresh(true);
    let status = repo.statuses(Some(&mut options))?;
    let conflicts = if status.iter().any(|entry| entry.status().is_conflicted()) {
        conflict_codes(repo)?
    } else {
        BTreeMap::new()
    };
    // Keep the entries alive while sorting borrowed raw names. Converting
// to text before the byte check would undercount invalid UTF-8 names.
    let entries: Vec<_> = status.iter().collect();
    let mut rows = Vec::with_capacity(entries.len());
    for entry in &entries {
        let flags = entry.status();
        let mut destination = entry.path_bytes();
        let mut source = None;
        if flags.is_index_renamed() && !flags.is_conflicted() {
            if let Some(delta) = entry.head_to_index() {
                destination = delta.new_file().path_bytes().unwrap_or(destination);
                source = delta.old_file().path_bytes();
            }
        }
        rows.push((flags == Status::WT_NEW, destination, source, flags));
    }
    rows.sort_unstable_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)));
    let report = rustv::rv_status_report(
        branch,
        limit,
        rows.len() as u64,
        |i| {
            let (_, path, old, _) = rows[i as usize];
            (path.len() as u64, old.map(|name| name.len() as u64))
        },
        |i| {
            let (untracked, path, old, flags) = rows[i as usize];
            let stages = flags.is_conflicted().then(|| {
                u64::from(conflicts.get(path).copied().unwrap_or(0))
            });
            let index = rustv::rv__IndexState(
                flags.is_index_renamed(),
                flags.is_index_new(),
                flags.is_index_deleted(),
                flags.is_index_typechange(),
                flags.is_index_modified(),
            );
            let work = rustv::rv__WorkState(
                flags.is_wt_deleted(),
                flags.is_wt_typechange(),
                flags.is_wt_modified(),
            );
            let name = |raw: &[u8]| std::str::from_utf8(raw).ok().map(str::to_owned);
            rustv::rv_StatusPath(
                rustv::rv__status_code(untracked, stages, index, work),
                name(path),
                old.and_then(name),
            )
        },
    );
    Ok(StatusReport {
        p_branch: report.p_branch,
        p_changes: RvList::from_shared(report.p_changes.into_shared()),
        p_truncated: report.p_truncated,
    })
}

pub fn rv_status_report(root: PathBuf, limit: u64) -> TaskFuture<Result<StatusReport, String>> {
    Box::pin(worker(move || {
        let repo = open_repository(&root).map_err(|e| e.to_string())?;
        worktree_report(&repo, limit)
            .map_err(|e| e.to_string())
    }))
}
