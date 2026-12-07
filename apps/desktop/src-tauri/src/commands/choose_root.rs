use std::path::PathBuf;

use anyhow::Result;
use bytewinter_core::scanner::resolve_paths;
use bytewinter_core::store::{default_store_path, open_store, save_roots};
use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;

use super::describe_error::describe_error;

// `async` runs the command off the main thread, which the blocking folder dialog
// requires.
/// Lets the user pick the folder to scan. Cancelling the dialog changes nothing.
#[tauri::command(async)]
pub fn choose_root(app: AppHandle) -> Result<(), String> {
    let Some(folder) = app.dialog().file().blocking_pick_folder() else {
        return Ok(());
    };
    let path = folder.into_path().map_err(|error| error.to_string())?;

    save(path).map_err(describe_error)
}

fn save(root: PathBuf) -> Result<()> {
    // Saved the way a scan records it, so the two can be matched up later.
    let roots = resolve_paths(&[root])?;

    save_roots(&open_store(&default_store_path()?)?, &roots)
}
