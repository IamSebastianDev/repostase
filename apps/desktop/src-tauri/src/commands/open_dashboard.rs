use tauri::{AppHandle, Emitter};

use crate::menu_bar::show_dashboard;

/// Opens the main window, optionally going straight to a sweep review.
#[tauri::command]
pub fn open_dashboard(app: AppHandle, review: bool) {
    show_dashboard(&app);

    if review {
        let _ = app.emit_to("main", "review-requested", ());
    }
}
