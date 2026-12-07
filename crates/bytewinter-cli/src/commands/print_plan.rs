use std::path::Path;

use bytewinter_core::git::LocalWork;
use bytewinter_core::sweep::{Kept, KeptReason, Plan, PlanItem, SkipReason};

use crate::format::{format_age, format_bytes};

/// Prints what a sweep would remove.
pub fn print_plan(plan: &Plan, now: i64) {
    let total = format_bytes(plan.reclaimable_bytes());
    println!("{total} in {} repositories\n", plan.items.len());

    for item in &plan.items {
        print_item(item, now);
    }

    print_kept(&plan.kept);
    print_active(&plan.active);
    print_skipped(plan);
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

/// Prints the folders that stay, and what keeps them.
fn print_kept(kept: &[Kept]) {
    // Unlike skipped repositories these are named one by one: the user can act on
    // each, by pushing the work or fixing the permissions.
    for Kept { repo, artifact } in kept {
        let folder = repo.join(&artifact.path);

        println!("\nKept: {}/  {}", folder.display(), format_bytes(artifact.bytes));
        println!("    {}", explain(repo, &artifact.reason));
    }
}

/// Says why a folder stays.
fn explain(repo: &Path, reason: &KeptReason) -> String {
    match reason {
        KeptReason::LocalWork { repository, work } => {
            format!("{} in {}", describe(*work), repo.join(repository).display())
        }
        KeptReason::NoPermission { path } => format!("no permission to remove {}", path.display()),
    }
}

/// Names a kind of local-only work.
fn describe(work: LocalWork) -> &'static str {
    match work {
        LocalWork::Uncommitted => "uncommitted files",
        LocalWork::Stash => "stashed changes",
        LocalWork::Unpushed => "unpushed commits",
        LocalWork::Unreadable => "unreadable repository",
    }
}

/// Prints how much sits in repositories that are only swept when picked.
fn print_active(active: &[PlanItem]) {
    if active.is_empty() {
        return;
    }

    let bytes = active.iter().map(|item| item.bytes).sum();

    println!("\nActive (not swept): {} in {} repositories", format_bytes(bytes), active.len());
}

/// Prints how many repositories were skipped, per reason.
fn print_skipped(plan: &Plan) {
    // Naming each skipped repository would drown the list that matters.
    let reasons = [(SkipReason::Pinned, "pinned"), (SkipReason::Building, "building")];

    for (reason, label) in reasons {
        let count = plan.skipped.iter().filter(|skipped| skipped.reason == reason).count();

        if count > 0 {
            println!("\nSkipped: {count} {label}");
        }
    }
}
