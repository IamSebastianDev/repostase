use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use anyhow::Result;
use bytewinter_core::clock::unix_now;
use bytewinter_core::rebuild::{RebuildRequest, RebuildStatus, rebuild_repo};
use bytewinter_core::store::{default_store_path, open_store};

use super::resolve_paths::resolve_paths;

/// Rebuilds a swept repository, printing the output of the build tools.
pub fn restore(repo: PathBuf, db: Option<PathBuf>) -> Result<()> {
    let store_path = db.map_or_else(default_store_path, Ok)?;
    let store = open_store(&store_path)?;
    let repo = resolve_paths(&[repo])?.remove(0);

    // The build runs in its own process group, so Ctrl-C in the terminal would not
    // reach it. We catch it and turn it into a cancel.
    let cancel = Arc::new(AtomicBool::new(false));
    let on_interrupt = Arc::clone(&cancel);
    ctrlc::set_handler(move || on_interrupt.store(true, Ordering::SeqCst))?;

    // Rebuilds can be slow, so the elapsed time is part of the report.
    let started = Instant::now();
    let request = RebuildRequest { repo: &repo, cancel: &cancel, now: unix_now() };
    let status = rebuild_repo(&store, &request, &mut |line| println!("{line}"))?;
    let seconds = started.elapsed().as_secs();

    match status {
        RebuildStatus::Restored => println!("Restored {} in {seconds}s", repo.display()),
        RebuildStatus::Cancelled => println!("Cancelled after {seconds}s"),
    }
    Ok(())
}
