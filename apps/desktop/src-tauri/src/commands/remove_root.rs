use std::path::PathBuf;

use anyhow::Result;
use bytewinter_core::store::{default_store_path, load_roots, open_store, save_roots};

use super::describe_error::describe_error;

/// Stops scanning a folder. Nothing on disk changes.
#[tauri::command]
pub fn remove_root(root: PathBuf) -> Result<(), String> {
    remove(&root).map_err(describe_error)
}

fn remove(root: &PathBuf) -> Result<()> {
    let store = open_store(&default_store_path()?)?;
    let mut roots = load_roots(&store)?;
    roots.retain(|candidate| candidate != root);

    save_roots(&store, &roots)
}
