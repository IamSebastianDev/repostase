use std::collections::HashSet;
use std::path::PathBuf;

use anyhow::Result;
use bytewinter_core::clock::unix_now;
use bytewinter_core::job::Job;
use bytewinter_core::scanner::{RepoStats, ScanReport, resolve_paths, scan_roots};
use bytewinter_core::store::{default_store_path, open_store, save_scan, swept_repos};
use bytewinter_core::sweep::{PlanConfig, RepoState, load_plan_config, repo_state, stored_plan_config};

use super::print_failures::print_failures;
use crate::format::{format_age, format_bytes};

/// Scans the roots, stores the snapshot and prints a summary.
pub fn scan(roots: &[PathBuf], db: Option<PathBuf>) -> Result<()> {
    // `--db` lets tests and experiments leave the real app data alone. The default
    // path is only worked out when none was given.
    let store_path = db.map_or_else(default_store_path, Ok)?;

    // We scan before opening the database: if a root is unavailable we stop here and
    // leave no trace.
    let allowlist = stored_plan_config(&store_path)?.allowlist;
    let report = scan_roots(&resolve_paths(roots)?, &allowlist, &Job::unattended())?;
    let mut store = open_store(&store_path)?;
    save_scan(&mut store, &report)?;

    print_summary(&report);
    println!("Snapshot saved to {}\n", store_path.display());
    let config = load_plan_config(&store)?;
    print_repos(&report, &config, &swept_repos(&store)?);
    print_failures(&report.failures);
    Ok(())
}

/// Prints the totals of a scan.
fn print_summary(report: &ScanReport) {
    let total: u64 = report.repos.iter().map(|repo| repo.sizes.total()).sum();

    println!("Scanned {} repositories ({} on disk)", report.repos.len(), format_bytes(total));
    println!("Reclaimable: {}", format_bytes(report.reclaimable_bytes()));
}

/// Prints one line per repository, most reclaimable first.
fn print_repos(report: &ScanReport, config: &PlanConfig, swept: &HashSet<PathBuf>) {
    let mut repos: Vec<&RepoStats> = report.repos.iter().collect();
    repos.sort_by(|a, b| b.sizes.regenerable.cmp(&a.sizes.regenerable).then_with(|| a.path.cmp(&b.path)));

    let now = unix_now();
    for repo in repos {
        let reclaimable = format_bytes(repo.sizes.regenerable);
        let total = format_bytes(repo.sizes.total());
        let age = format_age(repo.last_activity, now);

        let state = describe(repo_state(repo, config, swept, now));

        // The `>10` and `>14` right-align the values, so the columns line up.
        println!("{reclaimable:>10} reclaimable  {total:>10} total  {age:>14}  {state:<6}  {}", repo.path.display());
    }
}

/// Names a repository state.
fn describe(state: RepoState) -> &'static str {
    match state {
        RepoState::Active => "active",
        RepoState::Stale => "stale",
        RepoState::Pinned => "pinned",
        RepoState::Swept => "swept",
    }
}
