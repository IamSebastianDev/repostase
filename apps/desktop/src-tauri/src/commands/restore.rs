use std::path::PathBuf;
use std::sync::atomic::Ordering;

use anyhow::Result;
use bytewinter_core::clock::unix_now;
use bytewinter_core::overview::refresh_overview;
use bytewinter_core::rebuild::{RebuildRequest, RebuildStatus, login_shell_path, rebuild_repo};
use bytewinter_core::store::{default_store_path, load_roots, open_store};
use tauri::{AppHandle, Emitter, State};

use super::describe_error::describe_error;
use super::session::Session;

/// Rebuilds a swept repository. Returns `false` if it was cancelled.
#[tauri::command(async)]
pub fn restore(app: AppHandle, session: State<Session>, repo: PathBuf) -> Result<bool, String> {
    rebuild(&app, &session, repo).map_err(describe_error)
}

fn rebuild(app: &AppHandle, session: &Session, repo: PathBuf) -> Result<bool> {
    session.cancel.store(false, Ordering::SeqCst);
    let mut store = open_store(&default_store_path()?)?;

    // The build tools' output goes to the window line by line.
    let mut on_output = |line: &str| {
        let _ = app.emit("output", line);
    };
    let search_path = login_shell_path();
    let (cancel, search_path) = (&session.cancel, search_path.as_deref());
    let request = RebuildRequest { repo: &repo, cancel, search_path, now: unix_now() };
    let status = rebuild_repo(&store, &request, &mut on_output);

    // Even a failed rebuild may have written something, so the sizes are read again
    // before its error is passed on.
    let roots = load_roots(&store)?;
    refresh_overview(&mut store, &roots, &[repo], unix_now())?;

    Ok(status? == RebuildStatus::Restored)
}
