use tauri::{AppHandle, Manager};
use tauri_plugin_notification::NotificationExt;

/// Sends a macOS notification.
pub fn notify(app: &AppHandle, body: &str) {
    // A notification that cannot be shown is no reason to fail the job it reports.
    let _ = app.notification().builder().title("Bytewinter").body(body).show();
}

/// Sends a notification only if no window of the app has the user's attention.
pub fn notify_if_away(app: &AppHandle, body: &str) {
    let is_watching = app.webview_windows().values().any(|window| window.is_focused().unwrap_or(false));
    if is_watching {
        return;
    }

    notify(app, body);
}
