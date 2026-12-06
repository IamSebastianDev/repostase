use std::io;
use std::path::PathBuf;

use anyhow::Result;
use rayon::prelude::*;

use super::find_repos::find_repos;
use super::repo_stats::RepoStats;
use super::scan_repo::scan_repo;
use crate::clock::unix_now;

/// A repository that could not be scanned. One broken repository must not
/// sink a scan of fifty-eight, so failures are reported next to the results.
pub struct ScanFailure {
    pub path: PathBuf,
    pub error: String,
}

/// A snapshot of everything found below the scan roots.
pub struct ScanReport {
    pub roots: Vec<PathBuf>,
    pub scanned_at: i64,
    pub repos: Vec<RepoStats>,
    pub failures: Vec<ScanFailure>,
}

impl ScanReport {
    pub fn reclaimable_bytes(&self) -> u64 {
        self.repos.iter().map(|repo| repo.sizes.regenerable).sum()
    }
}

/// Scans every repository below the roots, in parallel.
///
/// An unavailable root fails the whole scan: a missing volume has to look like
/// an error, never like a drive that suddenly holds no repositories.
pub fn scan_roots(roots: &[PathBuf]) -> Result<ScanReport> {
    let mut paths = roots
        .iter()
        .map(|root| find_repos(root))
        .collect::<io::Result<Vec<_>>>()?
        .concat();

    // Overlapping roots would scan, and later count, a repository twice.
    paths.sort();
    paths.dedup();

    let outcomes: Vec<_> = paths
        .par_iter()
        .map(|path| {
            scan_repo(path).map_err(|error| ScanFailure {
                path: path.clone(),
                error: format!("{error:#}"),
            })
        })
        .collect();

    let (repos, failures) =
        outcomes
            .into_iter()
            .fold((vec![], vec![]), |(mut repos, mut failures), outcome| {
                match outcome {
                    Ok(repo) => repos.push(repo),
                    Err(failure) => failures.push(failure),
                }
                (repos, failures)
            });

    Ok(ScanReport {
        roots: roots.to_vec(),
        scanned_at: unix_now(),
        repos,
        failures,
    })
}
