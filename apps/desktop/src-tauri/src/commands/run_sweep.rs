use std::path::PathBuf;

use anyhow::{Context, Result, anyhow};
use bytewinter_core::size::format_bytes;
use bytewinter_core::sweep::SweepOutcome;
use tauri::{AppHandle, State};

use super::describe_error::describe_error;
use super::notify::notify_if_away;
use super::perform_sweep::perform_sweep;
use super::session::Session;

/// Deletes the build output of the selected repositories, permanently.
#[tauri::command(async)]
pub fn run_sweep(app: AppHandle, session: State<Session>, selected: Vec<PathBuf>) -> Result<SweepOutcome, String> {
    sweep(&app, &session, &selected).map_err(describe_error)
}

fn sweep(app: &AppHandle, session: &Session, selected: &[PathBuf]) -> Result<SweepOutcome> {
    let _job = session.start_job()?;

    // Taking the plan out means one review allows exactly one sweep.
    let mut reviewed = session.reviewed.lock().map_err(|_| anyhow!("the previous job crashed"))?;
    let mut prepared = reviewed.take().context("review the sweep first")?;
    drop(reviewed);
    prepared.plan.items.retain(|item| selected.contains(&item.path));

    let outcome = perform_sweep(app, session, &prepared)?;
    notify_if_away(app, &format!("Freed {}", format_bytes(outcome.freed_bytes())));

    Ok(outcome)
}
