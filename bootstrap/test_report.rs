// SPDX-License-Identifier: GPL-3.0-only
//! Machine-readable test results come only from the parent process. Never
//! parse test output or copy arbitrary program data into a CI artifact.
use super::{launch::Work, test_time::Outcome, Result};
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

pub(super) fn timeout(raw: Option<OsString>, report: bool, running: bool) -> Result<Option<u64>> {
    #[cfg(rv_scanner)]
    return super::scanner::rv_case_timeout(
        raw.map(|s| s.into_string().unwrap_or_default()),
        report,
        running,
    );
    #[cfg(not(rv_scanner))]
    {
        if !running && (report || raw.is_some()) {
            return Err("--timeout-ms and --report require running tests".into());
        }
        raw.map(|s| {
            s.to_str()
                .and_then(|s| s.parse().ok())
                .filter(|n| (1..=86_400_000).contains(n))
                .ok_or_else(|| "choose a test timeout of 1 to 86400000 ms".into())
        })
        .transpose()
    }
}

pub(super) struct Report {
    path: PathBuf,
    rows: String,
    passed: usize,
    failed: usize,
    // The current member has returned every status, independently of
    // whether the coverage collector also received every probe file.
    pub complete: bool,
}

// Compare prospective files before either one exists, including through
// relative paths and directory aliases.
fn destination(path: &Path) -> Result<PathBuf> {
    let name = path.file_name().ok_or("expected a test output filename")?;
    let directory = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let parent = directory
        .canonicalize()
        .map_err(|e| format!("{}: {e}", directory.display()))?;
    if !parent.is_dir() {
        return Err(format!(
            "expected a test output directory: {}",
            directory.display()
        ));
    }
    Ok(parent.join(name))
}

impl Report {
    pub fn new(file: OsString, lcov: Option<&Path>, trace: Option<&Path>) -> Result<Self> {
        let path = PathBuf::from(file);
        let target = destination(&path)?;
        for other in [lcov, trace].into_iter().flatten() {
            if target == destination(other)? {
                return Err(
                    "choose separate files for test results, coverage and time recording".into(),
                );
            }
        }
        match path.symlink_metadata() {
            Ok(_) => return Err(format!("test report already exists: {}", path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("{}: {e}", path.display())),
        }
        Ok(Self {
            path,
            rows: String::new(),
            passed: 0,
            failed: 0,
            complete: false,
        })
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn record(&mut self, package: &str, name: &str, location: &str, ms: u64, status: &Outcome) {
        let outcome = if status.success() {
            self.passed += 1;
            "passed"
        } else {
            self.failed += 1;
            if matches!(status, Outcome::Timeout(_)) {
                "timeout"
            } else {
                "failed"
            }
        };
        if !self.rows.is_empty() {
            self.rows.push(',');
        }
        #[cfg(rv_scanner)]
        self.rows.push_str(&super::scanner::rv_case_record(
            package.into(),
            name.into(),
            location.into(),
            ms,
            outcome.into(),
            status.to_string(),
        ));
        #[cfg(not(rv_scanner))]
        {
            use super::json::quote;
            use std::fmt::Write;
            write!(
                self.rows,
                r#"{{"package":{},"name":{},"location":{},"elapsed_ms":{ms},"outcome":"{outcome}","status":{}}}"#,
                quote(package), quote(name), quote(location), quote(&status.to_string()),
            ).unwrap();
        }
    }

    pub fn publish(self) -> Result<()> {
        if self.rows.is_empty() {
            return Err("a test report needs at least one test".into());
        }
        let parent = self
            .path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let work = Work::new(parent)?;
        let staged = work.0.join("report.json");
        let data = format!(
            "{{\"format\":\"rustv-test-1\",\"passed\":{},\"failed\":{},\"cases\":[{}]}}\n",
            self.passed, self.failed, self.rows,
        );
        // The target may have appeared during a run. Publish exclusively.
        fs::write(&staged, data)
            .and_then(|_| fs::hard_link(staged, &self.path))
            .map_err(|e| format!("cannot publish test report {}: {e}", self.path.display()))
    }
}
