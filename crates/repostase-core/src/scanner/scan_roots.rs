use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use anyhow::{Result, bail};
use rayon::prelude::*;
use serde::Serialize;

use super::find_repos::find_repos;
use super::repo_stats::RepoStats;
use super::scan_repo::scan_repo;
use crate::clock::unix_now;
use crate::job::{Job, Progress};
use crate::sweep::Ecosystem;

/// A repository that could not be scanned.
#[derive(Serialize)]
pub struct ScanFailure {
    pub path: PathBuf,
    pub error: String,
}

/// A snapshot of everything found below the scan roots.
pub struct ScanReport {
    pub roots: Vec<PathBuf>,
    /// Unix time the scan finished.
    pub scanned_at: i64,
    pub repos: Vec<RepoStats>,
    pub failures: Vec<ScanFailure>,
    /// Folders the app was not allowed to read.
    pub unreadable: Vec<PathBuf>,
}

impl ScanReport {
    /// Bytes of build output across all repositories.
    pub fn reclaimable_bytes(&self) -> u64 {
        self.repos.iter().map(|repo| repo.sizes.regenerable).sum()
    }
}

/// Scans every repository below the roots, in parallel.
pub fn scan_roots(roots: &[PathBuf], allowlist: &[Ecosystem], job: &Job) -> Result<ScanReport> {
    // An unavailable root fails the whole scan (the `?`): a missing volume has to
    // look like an error, never like a drive that holds no repositories anymore.
    let mut paths = Vec::new();
    let mut unreadable = Vec::new();
    for root in roots {
        let found = find_repos(root)?;
        paths.extend(found.repos);
        unreadable.extend(found.unreadable);
    }

    // Overlapping roots would count a repository twice. `dedup` only removes
    // neighbouring duplicates, hence the sort first.
    paths.sort();
    paths.dedup();

    let total = paths.len();
    let finished = AtomicUsize::new(0);
    let scan_next = |path: &PathBuf| {
        if job.is_cancelled() {
            return None;
        }

        let outcome = scan_or_report(path, allowlist);
        let done = finished.fetch_add(1, Ordering::SeqCst) + 1;
        (job.on_progress)(Progress { done, total, path });
        Some(outcome)
    };

    // Repositories are independent of each other, so rayon's `par_iter` spreads
    // them over all CPU cores for free.
    let outcomes: Vec<_> = paths.par_iter().filter_map(scan_next).collect();

    // A partial report must never exist: saved or planned from, it would read as
    // repositories that vanished.
    if job.is_cancelled() {
        bail!("scan cancelled");
    }

    // A broken repository is only listed as a failure. One bad checkout should not
    // cost the user the results for all the others.
    let mut repos = Vec::new();
    let mut failures = Vec::new();
    for outcome in outcomes {
        match outcome {
            Ok(repo) => repos.push(repo),
            Err(failure) => failures.push(failure),
        }
    }

    Ok(ScanReport { roots: roots.to_vec(), scanned_at: unix_now(), repos, failures, unreadable })
}

/// Scans one repository, attaching its path to any error.
fn scan_or_report(path: &Path, allowlist: &[Ecosystem]) -> Result<RepoStats, ScanFailure> {
    // `{error:#}` prints the whole chain of causes, not just the outermost one.
    scan_repo(path, allowlist).map_err(|error| ScanFailure { path: path.to_path_buf(), error: format!("{error:#}") })
}
