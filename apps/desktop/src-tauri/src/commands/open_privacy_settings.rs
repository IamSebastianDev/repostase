use std::process::Command;

// The address of the Full Disk Access pane. The app cannot grant itself access, it
// can only take the user to the switch.
const FULL_DISK_ACCESS: &str = "x-apple.systempreferences:com.apple.preference.security?Privacy_AllFiles";

/// Opens System Settings where Full Disk Access is granted.
#[tauri::command]
pub fn open_privacy_settings() -> Result<(), String> {
    let opened = Command::new("open").arg(FULL_DISK_ACCESS).status();

    opened.map(|_| ()).map_err(|error| error.to_string())
}
