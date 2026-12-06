use std::path::PathBuf;

use anyhow::Result;
use bytewinter_core::clock::unix_now;
use bytewinter_core::scanner::scan_roots;
use bytewinter_core::store::{default_store_path, open_store, save_scan};

use crate::format::{format_age, format_bytes};

/// Scans the roots, stores the snapshot and prints a summary.
pub fn scan(roots: &[PathBuf], db: Option<PathBuf>) -> Result<()> {
    let store_path = db.map_or_else(default_store_path, Ok)?;
    let report = scan_roots(roots)?;
    let mut store = open_store(&store_path)?;
    save_scan(&mut store, &report)?;

    let total: u64 = report.repos.iter().map(|repo| repo.sizes.total()).sum();
    println!(
        "Scanned {} repositories ({} on disk)",
        report.repos.len(),
        format_bytes(total)
    );
    println!("Reclaimable: {}", format_bytes(report.reclaimable_bytes()));
    println!("Snapshot saved to {}\n", store_path.display());

    let mut repos: Vec<_> = report.repos.iter().collect();
    repos.sort_by(|a, b| {
        b.sizes
            .regenerable
            .cmp(&a.sizes.regenerable)
            .then_with(|| a.path.cmp(&b.path))
    });
    for repo in repos {
        println!(
            "{:>10} reclaimable  {:>10} total  {:>14}  {}",
            format_bytes(repo.sizes.regenerable),
            format_bytes(repo.sizes.total()),
            format_age(repo.last_activity, unix_now()),
            repo.path.display(),
        );
    }

    for failure in &report.failures {
        eprintln!("skipped {}: {}", failure.path.display(), failure.error);
    }
    Ok(())
}
