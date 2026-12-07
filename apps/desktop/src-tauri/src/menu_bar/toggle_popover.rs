use tauri::{AppHandle, Manager};
use tauri_plugin_positioner::{Position, WindowExt};

/// Shows the popover under the menu bar icon, or hides it again.
pub fn toggle_popover(app: &AppHandle) {
    let Some(popover) = app.get_webview_window("tray") else {
        return;
    };

    // A window that cannot be moved or shown leaves nothing to recover, so those
    // results are ignored.
    if popover.is_visible().unwrap_or(false) {
        let _ = popover.hide();
        return;
    }

    let _ = popover.move_window(Position::TrayBottomCenter);
    let _ = popover.show();
    let _ = popover.set_focus();
}
