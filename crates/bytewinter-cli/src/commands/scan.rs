use std::path::PathBuf;

use anyhow::Result;
use bytewinter_core::clock::unix_now;
use bytewinter_core::scanner::{RepoStats, ScanReport, scan_roots};
use bytewinter_core::store::{default_store_path, open_store, save_scan};

use super::print_failures::print_failures;
use crate::format::{format_age, format_bytes};

/// Scans the roots, stores the snapshot and prints a summary.
pub fn scan(roots: &[PathBuf], db: Option<PathBuf>) -> Result<()> {
    // `--db` exists so tests and experiments can leave the real app data alone.
    // `map_or_else` only works out the default path when none was given.
    let store_path = db.map_or_else(default_store_path, Ok)?;

    // Scan before opening the database: if a root is unavailable we stop here and
    // leave no trace.
    let report = scan_roots(roots)?;
    let mut store = open_store(&store_path)?;
    save_scan(&mut store, &report)?;

    print_summary(&report);
    println!("Snapshot saved to {}\n", store_path.display());
    print_repos(&report);
    print_failures(&report.failures);
    Ok(())
}

fn print_summary(report: &ScanReport) {
    let total: u64 = report.repos.iter().map(|repo| repo.sizes.total()).sum();

    println!("Scanned {} repositories ({} on disk)", report.repos.len(), format_bytes(total));
    println!("Reclaimable: {}", format_bytes(report.reclaimable_bytes()));
}

/// One line per repository, with the most reclaimable space first.
fn print_repos(report: &ScanReport) {
    let mut repos: Vec<&RepoStats> = report.repos.iter().collect();
    repos.sort_by(|a, b| b.sizes.regenerable.cmp(&a.sizes.regenerable).then_with(|| a.path.cmp(&b.path)));

    let now = unix_now();
    for repo in repos {
        let reclaimable = format_bytes(repo.sizes.regenerable);
        let total = format_bytes(repo.sizes.total());
        let age = format_age(repo.last_activity, now);

        // The `>10` and `>14` pad the values to the right, so the columns line up.
        println!("{reclaimable:>10} reclaimable  {total:>10} total  {age:>14}  {}", repo.path.display());
    }
}
