use anyhow::Result;
use bytewinter_core::size::format_bytes;
use tauri::{AppHandle, Emitter, State};

use super::describe_error::describe_error;
use super::notify::notify;
use super::perform_sweep::perform_sweep;
use super::scan_and_plan::scan_and_plan;
use super::session::Session;

// There is no review in between: the popover asks for confirmation, and the plan
// is computed fresh here, with every safety rule applied, right before it is
// carried out.
/// Sweeps everything stale, permanently.
#[tauri::command(async)]
pub fn sweep_now(app: AppHandle, session: State<Session>) -> Result<(), String> {
    sweep_all(&app, &session).map_err(describe_error)
}

fn sweep_all(app: &AppHandle, session: &Session) -> Result<()> {
    let _job = session.start_job()?;
    let prepared = scan_and_plan(app, session, None)?;
    let outcome = perform_sweep(app, session, &prepared)?;

    // The popover is likely closed by now, so the result is always announced.
    notify(app, &format!("Freed {}", format_bytes(outcome.freed_bytes())));
    let _ = app.emit("overview-changed", ());

    Ok(())
}
