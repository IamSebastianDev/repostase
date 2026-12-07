use std::path::PathBuf;
use std::process::Command;

/// Shows a repository in Finder.
#[tauri::command]
pub fn reveal_repo(repo: PathBuf) -> Result<(), String> {
    let shown = Command::new("open").arg("-R").arg(repo).status();

    shown.map(|_| ()).map_err(|error| error.to_string())
}
