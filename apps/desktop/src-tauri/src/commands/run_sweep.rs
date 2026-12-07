use std::path::PathBuf;
use std::sync::atomic::Ordering;

use anyhow::{Context, Result, anyhow};
use bytewinter_core::clock::unix_now;
use bytewinter_core::job::Job;
use bytewinter_core::overview::refresh_overview;
use bytewinter_core::store::{default_store_path, open_store};
use bytewinter_core::sweep::{SweepOutcome, SweepRequest, execute_sweep};
use tauri::{AppHandle, State};

use super::describe_error::describe_error;
use super::emit_progress::emit_progress;
use super::session::Session;

/// Deletes the build output of the selected repositories, permanently.
#[tauri::command(async)]
pub fn run_sweep(app: AppHandle, session: State<Session>, selected: Vec<PathBuf>) -> Result<SweepOutcome, String> {
    sweep(&app, &session, &selected).map_err(describe_error)
}

fn sweep(app: &AppHandle, session: &Session, selected: &[PathBuf]) -> Result<SweepOutcome> {
    session.cancel.store(false, Ordering::SeqCst);

    // Taking the plan out means one review allows exactly one sweep.
    let mut reviewed = session.reviewed.lock().map_err(|_| anyhow!("the previous job crashed"))?;
    let mut prepared = reviewed.take().context("review the sweep first")?;
    drop(reviewed);
    prepared.plan.items.retain(|item| selected.contains(&item.path));

    let mut store = open_store(&default_store_path()?)?;
    let on_progress = emit_progress(app);
    let job = Job { cancel: &session.cancel, on_progress: &on_progress };
    let (roots, plan, config) = (&prepared.roots, &prepared.plan, &prepared.config);
    let request = SweepRequest { roots, plan, config, now: unix_now(), job: &job };

    let outcome = execute_sweep(&store, &request)?;

    // Bring the dashboard up to date with what is gone now.
    let mut changed: Vec<PathBuf> = outcome.removed.iter().map(|entry| entry.repo.clone()).collect();
    changed.dedup();
    refresh_overview(&mut store, &prepared.roots, &changed, unix_now())?;

    Ok(outcome)
}
