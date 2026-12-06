use std::path::PathBuf;

use anyhow::Result;
use bytewinter_core::clock::unix_now;
use bytewinter_core::scanner::scan_roots;
use bytewinter_core::sweep::{PlanConfig, SkipReason, plan_sweep};

use crate::format::{format_age, format_bytes};

/// Prints what a sweep would remove right now. Nothing is deleted.
pub fn plan(roots: &[PathBuf], stale_after_days: i64) -> Result<()> {
    let now = unix_now();
    let report = scan_roots(roots)?;
    let config = PlanConfig {
        stale_after_days,
        ..PlanConfig::default()
    };
    let plan = plan_sweep(&report.repos, &config, now);

    println!("Sweep plan (dry run, nothing is deleted)");
    println!(
        "{} in {} repositories\n",
        format_bytes(plan.reclaimable_bytes()),
        plan.items.len()
    );

    for item in &plan.items {
        println!(
            "{}  {}  {}",
            item.path.display(),
            format_bytes(item.bytes),
            format_age(item.last_activity, now)
        );
        for artifact in &item.artifacts {
            println!(
                "    {}/  {}",
                artifact.path.display(),
                format_bytes(artifact.bytes)
            );
        }
        if item.kept_uncommitted_files > 0 {
            println!(
                "    {} uncommitted files stay untouched",
                item.kept_uncommitted_files
            );
        }
    }

    for (reason, label) in [
        (SkipReason::Pinned, "pinned"),
        (SkipReason::Active, "active"),
        (SkipReason::Building, "building"),
    ] {
        let count = plan
            .skipped
            .iter()
            .filter(|skipped| skipped.reason == reason)
            .count();
        if count > 0 {
            println!("\nSkipped: {count} {label}");
        }
    }

    for failure in &report.failures {
        eprintln!("skipped {}: {}", failure.path.display(), failure.error);
    }
    Ok(())
}
