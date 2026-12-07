use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

use anyhow::{Result, anyhow};
use bytewinter_core::job::Job;
use bytewinter_core::store::{default_store_path, load_roots, open_store, save_scan};
use bytewinter_core::sweep::{PlanConfig, PrepareRequest, PreparedSweep, prepare_repo_sweep, prepare_sweep};
use serde_json::{Value, json};
use tauri::{AppHandle, State};

use super::describe_error::describe_error;
use super::emit_progress::emit_progress;
use super::session::Session;

/// Scans the saved folders, or only one repository in them, and returns what a
/// sweep would do.
#[tauri::command(async)]
pub fn plan_sweep(app: AppHandle, session: State<Session>, only: Option<PathBuf>) -> Result<Value, String> {
    review(&app, &session, only.as_deref()).map_err(describe_error)
}

fn review(app: &AppHandle, session: &Session, only: Option<&Path>) -> Result<Value> {
    session.cancel.store(false, Ordering::SeqCst);
    let store_path = default_store_path()?;
    let roots = load_roots(&open_store(&store_path)?)?;

    // Scan and plan, reporting progress to the window.
    let on_progress = emit_progress(app);
    let job = Job { cancel: &session.cancel, on_progress: &on_progress };
    let stale_after_days = PlanConfig::default().stale_after_days;
    let request = PrepareRequest { roots: &roots, store_path: &store_path, stale_after_days, job: &job };
    let prepared = match only {
        Some(repo) => prepare_repo_sweep(&request, repo)?,
        None => scan_and_plan(&request)?,
    };

    let failures = prepared.report.failures.len();
    let answer = json!({ "plan": &prepared.plan, "now": prepared.now, "failures": failures });
    let mut reviewed = session.reviewed.lock().map_err(|_| anyhow!("the previous job crashed"))?;
    *reviewed = Some(prepared);

    Ok(answer)
}

fn scan_and_plan(request: &PrepareRequest) -> Result<PreparedSweep> {
    let prepared = prepare_sweep(request)?;

    // Every full scan is kept as a snapshot, for the dashboard and its history.
    save_scan(&mut open_store(request.store_path)?, &prepared.report)?;

    Ok(prepared)
}
