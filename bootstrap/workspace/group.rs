// SPDX-License-Identifier: GPL-3.0-only
//! Native package workspaces. Membership never implicitly imports another
//! package. Each member has its own local dependency graph and lockfile.
use super::super::{launch, lockfile};
#[cfg(rv_scanner)]
use super::super::scanner;
#[cfg(not(rv_scanner))]
use super::super::watch::take;
use super::{canonical, read_manifest, Project, Result, MANIFEST};
#[cfg(not(rv_scanner))]
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

#[cfg(not(rv_scanner))]
const USAGE: &str = "expected --workspace [--package NAME] [DIRECTORY | RustV.toml]";

pub(crate) struct Group {
    pub root: PathBuf,
    pub projects: Vec<Project>,
    locked: bool,
}

#[cfg(rv_scanner)]
fn selection(args: &[OsString]) -> Result<(Option<String>, bool, Option<OsString>)> {
    let plan = scanner::rv_workspace_plan(launch::option_words(args), |i| {
        args[i as usize].to_str().map(str::to_owned)
    })?;
    Ok((plan.p_package, plan.p_locked, plan.p_location.map(|i| args[i as usize].clone())))
}

#[cfg(not(rv_scanner))]
fn selection(args: &[OsString]) -> Result<(Option<String>, bool, Option<OsString>)> {
    let mut args = args.to_vec();
    let package = launch::option(&mut args, "--package")?
        .map(OsString::into_string)
        .transpose()
        .map_err(|_| "expected a UTF-8 member name")?;
    let locked = take(&mut args, "--locked");
    if !take(&mut args, "--workspace")
        || args.len() > 1
        || args.iter().any(|a| a.as_encoded_bytes().starts_with(b"-"))
    {
        return Err(USAGE.into());
    }
    Ok((package, locked, args.pop()))
}

fn start_directory(path: Option<&OsString>) -> Result<PathBuf> {
    match path {
        Some(value) => {
            let mut dir = Path::new(value);
            if dir.file_name().is_some_and(|name| name == MANIFEST) && !dir.is_dir() {
                dir = dir
                    .parent()
                    .filter(|p| !p.as_os_str().is_empty())
                    .unwrap_or(Path::new("."));
            }
            canonical(dir)
        }
        // Normalize the root just like the members. On Windows canonical
        // paths may have a verbatim prefix missing from current_dir().
        None => canonical(Path::new(".")),
    }
}

#[cfg(not(rv_scanner))]
fn discover(path: Option<&OsString>) -> Result<(PathBuf, Vec<PathBuf>)> {
    let start = start_directory(path)?;
    for root in start.ancestors() {
        let manifest = root.join(MANIFEST);
        if manifest.try_exists().map_err(|e| e.to_string())? {
            let package = read_manifest(&manifest)?;
            if !package.members.is_empty() {
                return Ok((root.to_owned(), package.members));
            }
        }
        // An explicit path names the workspace itself. Implicit discovery
        // stays within the repository, including inside a Git worktree.
        if path.is_some() || root.join(".git").exists() {
            break;
        }
    }
    Err(format!(
        "no [workspace] with members in {MANIFEST} for {}",
        start.display()
    ))
}

#[cfg(not(rv_scanner))]
fn member(root: &Path, relative: &Path) -> Result<PathBuf> {
    let mut path = root.to_owned();
    for part in relative.components() {
        if !matches!(part, std::path::Component::Normal(_)) {
            return Err(format!("invalid member {}", relative.display()));
        }
        path.push(part);
        if !path.symlink_metadata().is_ok_and(|info| info.is_dir()) {
            return Err(format!(
                "expected a workspace member directory at {}",
                path.display()
            ));
        }
    }
    let path = canonical(&path)?;
    if path == root
        || !path.starts_with(root)
        || path.ends_with(MANIFEST)
        || !path.join(MANIFEST).is_file()
    {
        return Err(format!(
            "workspace member {} needs its own {MANIFEST} inside the workspace",
            relative.display()
        ));
    }
    Ok(path)
}

#[cfg(not(rv_scanner))]
fn projects(root: &Path, members: &[PathBuf], package: Option<String>) -> Result<Vec<Project>> {
    let mut paths = BTreeSet::new();
    let mut names = BTreeMap::new();
    let mut projects = vec![];
    for (index, relative) in members.iter().enumerate() {
        let path = member(root, relative)?;
        if !paths.insert(path.clone()) {
            return Err(format!("duplicate workspace member {}", relative.display()));
        }
        let project =
            Project::load(&path).map_err(|e| format!("{}: {e}", relative.display()))?;
        let keep = {
            if let Some(first) = names.insert(project.name.clone(), index) {
                return Err(format!(
                    "duplicate package name {} in {} and {}",
                    project.name,
                    members[first].display(),
                    relative.display()
                ));
            }
            package.as_ref().is_none_or(|name| *name == project.name)
        };
        if keep {
            projects.push(project);
        }
    }
    if let Some(name) = package.filter(|_| projects.is_empty()) {
        return Err(format!(
            "unknown package {name:?}. Members include {}",
            names.keys().cloned().collect::<Vec<_>>().join(", ")
        ));
    }
    Ok(projects)
}

#[cfg(rv_scanner)]
fn discover(path: Option<&OsString>) -> Result<(PathBuf, Vec<PathBuf>)> {
    let start = start_directory(path)?;
    let ancestors: Vec<_> = start.ancestors().collect();
    let mut members = Vec::new();
    let index = scanner::rv_workspace_root(
        ancestors.len() as u64, path.is_some(),
        |i| {
            let manifest = ancestors[i as usize].join(MANIFEST);
            if !manifest.try_exists().map_err(|e| e.to_string())? {
                return Ok(false);
            }
            members = read_manifest(&manifest)?.members;
            Ok(!members.is_empty())
        },
        |i| ancestors[i as usize].join(".git").exists(),
        || start.display().to_string(),
    )?;
    Ok((ancestors[index as usize].to_owned(), members))
}

#[cfg(rv_scanner)]
fn member(root: &Path, relative: &Path) -> Result<PathBuf> {
    use scanner::rv_WorkspaceDirectory as Step;
    use std::path::Component;
    let mut parts = relative.components();
    let mut path = root.to_owned();
    scanner::rv_workspace_directory(relative.display().to_string(), || {
        Ok(match parts.next() {
            Some(Component::Normal(part)) => {
                path.push(part);
                if path.symlink_metadata().is_ok_and(|info| info.is_dir()) {
                    Step::v_Segment
                } else {
                    Step::v_Missing(path.display().to_string())
                }
            }
            Some(_) => Step::v_Invalid,
            None => {
                path = canonical(&path)?;
                let child = path != root && path.starts_with(root);
                let reserved = path.ends_with(MANIFEST);
                Step::v_Resolved(child, reserved, child && !reserved && path.join(MANIFEST).is_file())
            }
        })
    })?;
    Ok(path)
}

#[cfg(rv_scanner)]
fn projects(root: &Path, members: &[PathBuf], package: Option<String>) -> Result<Vec<Project>> {
    let mut paths = BTreeSet::new();
    let mut selected = vec![];
    // Retain only the current project while checking its name. A name
    // filter need not hold every member's source graph in memory.
    let pending = std::cell::Cell::new(None);
    scanner::rv_workspace_projects(
        members.len() as u64, package, |i| members[i as usize].display().to_string(),
        |i| {
            let relative = &members[i as usize];
            let path = member(root, relative)?;
            if !paths.insert(path.clone()) { return Ok(None); }
            let project = Project::load(&path).map_err(|e| format!("{}: {e}", relative.display()))?;
            let name = project.name.clone();
            pending.set(Some(project));
            Ok(Some(name))
        },
        |_| selected.push(pending.take().expect("just loaded a workspace member")),
        |name| format!("{name:?}"),
    )?;
    Ok(selected)
}

impl Project {
    fn library_entry(&self) -> bool {
        self.entry.file_name().is_some_and(|name| name == "lib.rv")
    }

    pub fn source_check(
        &self,
        library: bool,
        report: Option<&super::super::source_diagnostics::Report>,
        target: Option<super::super::capabilities::Target>,
    ) -> Result<()> {
        let files: Vec<_> = self
            .files
            .iter()
            .map(|p| p.as_os_str().to_owned())
            .collect();
        super::super::frontend::source_check(
            &files,
            library || self.library_entry(),
            None,
            report,
            &self.packages,
            target,
            Some(self),
        )
    }
}

impl Group {
    pub fn requested(args: &[OsString]) -> bool {
        args.iter().any(|arg| arg == "--workspace")
    }

    pub fn load(args: &[OsString]) -> Result<Self> {
        let (package, locked, path) = selection(args)?;
        let (root, members) = discover(path.as_ref())?;
        let projects = projects(&root, &members, package)?;
        // Never execute a single package's tests if a selected lock is stale.
        if locked {
            for project in &projects {
                lockfile::verify(project)?;
            }
        }
        Ok(Self {
            root,
            projects,
            locked,
        })
    }

    #[cfg(rv_scanner)]
    pub fn each(&self, action: &str, mut visit: impl FnMut(&Project) -> Result<()>) -> Result<()> {
        scanner::rv_workspace_each(
            action.into(), self.projects.len() as u64,
            |i| self.projects[i as usize].name.clone(),
            |i| visit(&self.projects[i as usize]),
            |line| eprintln!("{line}"),
        )
    }

    #[cfg(not(rv_scanner))]
    pub fn each(&self, action: &str, mut visit: impl FnMut(&Project) -> Result<()>) -> Result<()> {
        let mut failed = vec![];
        for project in &self.projects {
            eprintln!("{action} {}", project.name);
            if let Err(error) = visit(project) {
                eprintln!("{}: {error}", project.name);
                failed.push(project.name.as_str());
            }
        }
        if failed.is_empty() {
            Ok(())
        } else {
            Err(format!(
                "{} of {} workspace packages failed: {}",
                failed.len(),
                self.projects.len(),
                failed.join(", ")
            ))
        }
    }

    // A previous suite may have written a dependency or added a source.
    // Check the actual graph again before starting the next locked suite.
    pub fn test_inputs(&self, project: &Project) -> Result<Option<Project>> {
        if !self.locked {
            return Ok(None);
        }
        let current = Project::load(&project.root)?;
        if current.name != project.name {
            return Err("workspace package changed while running tests".into());
        }
        lockfile::verify(&current)?;
        Ok(Some(current))
    }

    pub fn check(&self, fast: bool, library: bool, cache: Option<&Path>,
                 target: Option<super::super::capabilities::Target>) -> Result<()> {
        if fast && cache.is_some() {
            return Err("--incremental-dir applies to full checks. Omit it for --fast".into());
        }
        self.each("Checking", |project| {
            if fast {
                return project.source_check(library, None, target);
            }
            let library = library || project.library_entry();
            let mut args = vec![OsString::from("check")];
            if library {
                args.push("--lib".into());
            }
            if self.locked {
                args.push("--locked".into());
            }
            if let Some(dir) = cache {
                args.extend(["--incremental-dir".into(), dir.as_os_str().to_owned()]);
            }
            args.push(project.root.clone().into_os_string());
            super::super::run_args(args, None)
        })
    }
}
