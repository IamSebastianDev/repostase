use tauri::{AppHandle, Manager};

/// Brings the main window to the front and puts the popover away.
pub fn show_dashboard(app: &AppHandle) {
    if let Some(popover) = app.get_webview_window("tray") {
        let _ = popover.hide();
    }

    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let _ = window.unminimize();
    let _ = window.show();
    let _ = window.set_focus();
}
