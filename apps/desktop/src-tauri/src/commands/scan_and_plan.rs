use std::path::Path;

use anyhow::Result;
use bytewinter_core::job::Job;
use bytewinter_core::store::{default_store_path, load_roots, open_store, save_scan};
use bytewinter_core::sweep::{PlanConfig, PrepareRequest, PreparedSweep, prepare_repo_sweep, prepare_sweep};
use tauri::AppHandle;

use super::emit_progress::emit_progress;
use super::session::Session;

/// Scans the saved folders, or only one repository in them, and plans a sweep.
pub fn scan_and_plan(app: &AppHandle, session: &Session, only: Option<&Path>) -> Result<PreparedSweep> {
    let store_path = default_store_path()?;
    let roots = load_roots(&open_store(&store_path)?)?;

    // Scan and plan, reporting progress to the windows.
    let on_progress = emit_progress(app);
    let job = Job { cancel: &session.cancel, on_progress: &on_progress };
    let stale_after_days = PlanConfig::default().stale_after_days;
    let request = PrepareRequest { roots: &roots, store_path: &store_path, stale_after_days, job: &job };
    if let Some(repo) = only {
        return prepare_repo_sweep(&request, repo);
    }
    let prepared = prepare_sweep(&request)?;

    // Every full scan is kept as a snapshot, for the dashboard and its history.
    save_scan(&mut open_store(&store_path)?, &prepared.report)?;

    Ok(prepared)
}
