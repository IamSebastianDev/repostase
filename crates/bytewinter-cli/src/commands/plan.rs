use std::path::PathBuf;

use anyhow::Result;
use bytewinter_core::clock::unix_now;
use bytewinter_core::scanner::scan_roots;
use bytewinter_core::sweep::{Plan, PlanConfig, PlanItem, SkipReason, plan_sweep};

use super::print_failures::print_failures;
use crate::format::{format_age, format_bytes};

/// Prints what a sweep would remove right now. Deletes nothing.
pub fn plan(roots: &[PathBuf], stale_after_days: i64) -> Result<()> {
    // We scan fresh instead of reading the last snapshot: a plan decides what may be
    // deleted, so it has to be based on what is on disk now, not yesterday.
    let now = unix_now();
    let report = scan_roots(roots)?;
    let config = PlanConfig { stale_after_days, ..PlanConfig::default() };
    let plan = plan_sweep(&report.repos, &config, now);

    let total = format_bytes(plan.reclaimable_bytes());
    println!("Sweep plan (dry run, nothing is deleted)");
    println!("{total} in {} repositories\n", plan.items.len());

    for item in &plan.items {
        print_item(item, now);
    }

    print_skipped(&plan);
    print_failures(&report.failures);
    Ok(())
}

/// Prints one repository of the plan with its folders.
fn print_item(item: &PlanItem, now: i64) {
    // Every folder is listed by name: the point of a review is to see exactly what
    // would go, not just a total.
    let age = format_age(item.last_activity, now);
    println!("{}  {}  {age}", item.path.display(), format_bytes(item.bytes));

    for artifact in &item.artifacts {
        println!("    {}/  {}", artifact.path.display(), format_bytes(artifact.bytes));
    }

    if item.kept_uncommitted_files > 0 {
        println!("    {} uncommitted files stay untouched", item.kept_uncommitted_files);
    }
}

/// Prints how many repositories were skipped, per reason.
fn print_skipped(plan: &Plan) {
    // Naming each skipped repository would drown the list that matters.
    let reasons = [(SkipReason::Pinned, "pinned"), (SkipReason::Active, "active"), (SkipReason::Building, "building")];

    for (reason, label) in reasons {
        let count = plan.skipped.iter().filter(|skipped| skipped.reason == reason).count();

        if count > 0 {
            println!("\nSkipped: {count} {label}");
        }
    }
}
