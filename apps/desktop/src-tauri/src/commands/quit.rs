use tauri::AppHandle;

/// Ends the app.
#[tauri::command]
pub fn quit(app: AppHandle) {
    app.exit(0);
}
