use tauri::{Window, WindowEvent};

/// Keeps the app in the menu bar when its windows are dismissed.
pub fn handle_window_event(window: &Window, event: &WindowEvent) {
    // Closing the dashboard only hides it: the app stays in the menu bar and can be
    // opened again. Quitting is its own, explicit action.
    if let WindowEvent::CloseRequested { api, .. } = event {
        api.prevent_close();
        let _ = window.hide();
        return;
    }

    // A popover goes away as soon as attention moves elsewhere.
    if window.label() == "tray" && matches!(event, WindowEvent::Focused(false)) {
        let _ = window.hide();
    }
}
