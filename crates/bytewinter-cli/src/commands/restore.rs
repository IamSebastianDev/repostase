use std::path::PathBuf;
use std::time::Instant;

use anyhow::Result;
use bytewinter_core::clock::unix_now;
use bytewinter_core::rebuild::{RebuildRequest, RebuildStatus, rebuild_repo};
use bytewinter_core::scanner::{resolve_paths, scan_repo};
use bytewinter_core::store::{default_store_path, open_store};
use bytewinter_core::sweep::load_plan_config;

use super::cancel_on_interrupt::cancel_on_interrupt;
use crate::format::format_bytes;

/// Rebuilds a swept repository, printing the output of the build tools.
pub fn restore(repo: PathBuf, db: Option<PathBuf>) -> Result<()> {
    let store_path = db.map_or_else(default_store_path, Ok)?;
    let store = open_store(&store_path)?;
    let repo = resolve_paths(&[repo])?.remove(0);

    // The build runs in its own process group, so Ctrl-C in the terminal would not
    // reach it. We catch it and turn it into a cancel.
    let cancel = cancel_on_interrupt()?;

    // Rebuilds can be slow, so the elapsed time is part of the report.
    let started = Instant::now();
    // A terminal already has the user's `PATH`, so nothing needs replacing.
    let request = RebuildRequest { repo: &repo, cancel: &cancel, search_path: None, now: unix_now() };
    let status = rebuild_repo(&store, &request, &mut |line| println!("{line}"))?;
    let seconds = started.elapsed().as_secs();

    if status == RebuildStatus::Cancelled {
        println!("Cancelled after {seconds}s");
        return Ok(());
    }

    // A fresh look at the repository shows what the rebuild brought back.
    let allowlist = load_plan_config(&store)?.allowlist;
    let rebuilt = format_bytes(scan_repo(&repo, &allowlist)?.sizes.regenerable);
    println!("Restored {} in {seconds}s, {rebuilt} of build output", repo.display());
    Ok(())
}
