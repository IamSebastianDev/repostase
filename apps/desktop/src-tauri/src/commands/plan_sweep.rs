use std::sync::atomic::Ordering;

use anyhow::{Result, anyhow};
use bytewinter_core::job::Job;
use bytewinter_core::store::{default_store_path, load_roots, open_store, save_scan};
use bytewinter_core::sweep::{PlanConfig, PrepareRequest, prepare_sweep};
use serde_json::{Value, json};
use tauri::{AppHandle, State};

use super::describe_error::describe_error;
use super::emit_progress::emit_progress;
use super::session::Session;

/// Scans the saved folders and returns what a sweep would do.
#[tauri::command(async)]
pub fn plan_sweep(app: AppHandle, session: State<Session>) -> Result<Value, String> {
    review(&app, &session).map_err(describe_error)
}

fn review(app: &AppHandle, session: &Session) -> Result<Value> {
    session.cancel.store(false, Ordering::SeqCst);
    let store_path = default_store_path()?;
    let roots = load_roots(&open_store(&store_path)?)?;

    // Scan and plan, reporting progress to the window.
    let on_progress = emit_progress(app);
    let job = Job { cancel: &session.cancel, on_progress: &on_progress };
    let stale_after_days = PlanConfig::default().stale_after_days;
    let request = PrepareRequest { roots: &roots, store_path: &store_path, stale_after_days, job: &job };
    let prepared = prepare_sweep(&request)?;

    // Every scan is kept as a snapshot, for the history chart.
    save_scan(&mut open_store(&store_path)?, &prepared.report)?;

    let failures = prepared.report.failures.len();
    let answer = json!({ "plan": &prepared.plan, "now": prepared.now, "failures": failures });
    let mut reviewed = session.reviewed.lock().map_err(|_| anyhow!("the previous job crashed"))?;
    *reviewed = Some(prepared);

    Ok(answer)
}
