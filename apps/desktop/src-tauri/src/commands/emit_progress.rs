use bytewinter_core::job::Progress;
use tauri::{AppHandle, Emitter};

/// Returns a progress callback that forwards to the window.
pub fn emit_progress(app: &AppHandle) -> impl Fn(Progress) + Sync + '_ {
    // A lost progress event is not worth failing a job over, hence `let _`.
    move |progress| {
        let _ = app.emit("progress", progress);
    }
}
