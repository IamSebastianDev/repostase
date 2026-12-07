use std::path::PathBuf;

use anyhow::Result;
use bytewinter_core::scanner::resolve_paths;
use bytewinter_core::store::{default_store_path, load_roots, open_store, save_roots};
use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;

use super::describe_error::describe_error;

// `async` runs the command off the main thread, which the blocking folder dialog
// requires.
/// Lets the user pick another folder to scan. Cancelling the dialog changes nothing.
#[tauri::command(async)]
pub fn add_root(app: AppHandle) -> Result<(), String> {
    let Some(folder) = app.dialog().file().blocking_pick_folder() else {
        return Ok(());
    };
    let path = folder.into_path().map_err(|error| error.to_string())?;

    add(path).map_err(describe_error)
}

fn add(root: PathBuf) -> Result<()> {
    let store = open_store(&default_store_path()?)?;
    let mut roots = load_roots(&store)?;
    // Saved the way a scan records it, so the two can be matched up later. A folder
    // that is already listed is stored once.
    roots.extend(resolve_paths(&[root])?);

    save_roots(&store, &roots)
}
