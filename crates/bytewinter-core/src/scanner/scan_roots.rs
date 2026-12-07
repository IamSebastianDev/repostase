use std::path::{Path, PathBuf};

use anyhow::Result;
use rayon::prelude::*;

use super::find_repos::find_repos;
use super::repo_stats::RepoStats;
use super::scan_repo::scan_repo;
use crate::clock::unix_now;

/// A repository that could not be scanned.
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
}

impl ScanReport {
    /// Bytes of build output across all repositories.
    pub fn reclaimable_bytes(&self) -> u64 {
        self.repos.iter().map(|repo| repo.sizes.regenerable).sum()
    }
}

/// Scans every repository below the roots, in parallel.
pub fn scan_roots(roots: &[PathBuf]) -> Result<ScanReport> {
    // An unavailable root fails the whole scan (the `?`): a missing volume has to
    // look like an error, never like a drive that holds no repositories anymore.
    let mut paths = Vec::new();
    for root in roots {
        paths.extend(find_repos(root)?);
    }

    // Overlapping roots would count a repository twice. `dedup` only removes
    // neighbouring duplicates, hence the sort first.
    paths.sort();
    paths.dedup();

    // Repositories are independent of each other, so rayon's `par_iter` spreads
    // them over all CPU cores for free.
    let outcomes: Vec<_> = paths.par_iter().map(|path| scan_or_report(path)).collect();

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

    Ok(ScanReport { roots: roots.to_vec(), scanned_at: unix_now(), repos, failures })
}

/// Scans one repository, attaching its path to any error.
fn scan_or_report(path: &Path) -> Result<RepoStats, ScanFailure> {
    // `{error:#}` prints the whole chain of causes, not just the outermost one.
    scan_repo(path).map_err(|error| ScanFailure { path: path.to_path_buf(), error: format!("{error:#}") })
}
