use std::path::{Path, PathBuf};

use anyhow::{Result, anyhow};
use bytewinter_core::size::format_bytes;
use serde_json::{Value, json};
use tauri::{AppHandle, State};

use super::describe_error::describe_error;
use super::notify::notify_if_away;
use super::scan_and_plan::scan_and_plan;
use super::session::Session;

/// Scans the saved folders, or only one repository in them, and returns what a
/// sweep would do.
#[tauri::command(async)]
pub fn plan_sweep(app: AppHandle, session: State<Session>, only: Option<PathBuf>) -> Result<Value, String> {
    review(&app, &session, only.as_deref()).map_err(describe_error)
}

fn review(app: &AppHandle, session: &Session, only: Option<&Path>) -> Result<Value> {
    let _job = session.start_job()?;
    let prepared = scan_and_plan(app, session, only)?;

    // A scan takes a while, and the user may well have turned to something else.
    let ready = format_bytes(prepared.plan.reclaimable_bytes());
    notify_if_away(app, &format!("{ready} ready to reclaim"));

    let failures = prepared.report.failures.len();
    let answer = json!({ "plan": &prepared.plan, "now": prepared.now, "failures": failures });
    let mut reviewed = session.reviewed.lock().map_err(|_| anyhow!("the previous job crashed"))?;
    *reviewed = Some(prepared);

    Ok(answer)
}
