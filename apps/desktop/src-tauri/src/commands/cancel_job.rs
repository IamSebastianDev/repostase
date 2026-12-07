use std::sync::atomic::Ordering;

use tauri::State;

use super::session::Session;

/// Asks the running scan or sweep to stop.
#[tauri::command]
pub fn cancel_job(session: State<Session>) {
    session.cancel.store(true, Ordering::SeqCst);
}
