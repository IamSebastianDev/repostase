use tauri::{AppHandle, RunEvent};

use super::show_dashboard::show_dashboard;

/// Brings the dashboard back when the Dock icon is clicked.
pub fn handle_run_event(app: &AppHandle, event: RunEvent) {
    if matches!(event, RunEvent::Reopen { .. }) {
        show_dashboard(app);
    }
}
