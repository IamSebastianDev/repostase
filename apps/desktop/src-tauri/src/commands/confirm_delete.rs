use anyhow::{Context, Result, anyhow};
use bytewinter_core::clock::unix_now;
use bytewinter_core::removal::delete_repo;
use bytewinter_core::store::{default_store_path, open_store};
use tauri::{AppHandle, Emitter, State};

use super::describe_error::describe_error;
use super::session::Session;

/// Deletes the repository that was last reviewed.
#[tauri::command(async)]
pub fn confirm_delete(app: AppHandle, session: State<Session>) -> Result<(), String> {
    delete(&app, &session).map_err(describe_error)
}

fn delete(app: &AppHandle, session: &Session) -> Result<()> {
    let _job = session.start_job()?;

    // `take` empties the slot, so one review allows one deletion.
    let mut removal = session.removal.lock().map_err(|_| anyhow!("the previous job crashed"))?;
    let preview = removal.take().context("nothing was reviewed")?;

    let mut store = open_store(&default_store_path()?)?;
    delete_repo(&mut store, &preview, unix_now())?;
    let _ = app.emit("overview-changed", ());

    Ok(())
}
