use std::path::PathBuf;

use anyhow::Result;
use bytewinter_core::clock::unix_now;
use bytewinter_core::job::Job;
use bytewinter_core::overview::refresh_overview;
use bytewinter_core::store::{default_store_path, open_store};
use bytewinter_core::sweep::{PreparedSweep, SweepOutcome, SweepRequest, execute_sweep, load_plan_config};
use tauri::AppHandle;

use super::emit_progress::emit_progress;
use super::session::Session;

/// Carries out a prepared sweep and brings the dashboard up to date.
pub fn perform_sweep(app: &AppHandle, session: &Session, prepared: &PreparedSweep) -> Result<SweepOutcome> {
    let mut store = open_store(&default_store_path()?)?;
    let on_progress = emit_progress(app);
    let job = Job { cancel: &session.cancel, on_progress: &on_progress };
    // Read again, so a pin or a threshold changed since the review still holds.
    let config = load_plan_config(&store)?;
    let (roots, plan) = (&prepared.roots, &prepared.plan);
    let request = SweepRequest { roots, plan, config: &config, now: unix_now(), job: &job };
    let outcome = execute_sweep(&store, &request)?;

    // Only the repositories that lost something are scanned again.
    let mut changed: Vec<PathBuf> = outcome.removed.iter().map(|entry| entry.repo.clone()).collect();
    changed.dedup();
    refresh_overview(&mut store, roots, &changed, unix_now())?;

    Ok(outcome)
}
