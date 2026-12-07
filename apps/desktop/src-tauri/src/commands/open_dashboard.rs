use tauri::{AppHandle, Emitter};

use crate::menu_bar::show_dashboard;

/// Opens the main window, optionally asking it for a view: "review" or "settings".
#[tauri::command]
pub fn open_dashboard(app: AppHandle, view: Option<String>) {
    show_dashboard(&app);

    if let Some(view) = view {
        let _ = app.emit_to("main", &format!("{view}-requested"), ());
    }
}
