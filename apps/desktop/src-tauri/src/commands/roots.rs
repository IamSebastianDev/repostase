use std::path::PathBuf;

use anyhow::Result;
use bytewinter_core::store::{default_store_path, load_roots, open_store};

use super::describe_error::describe_error;

/// Returns the folders that are scanned.
#[tauri::command]
pub fn roots() -> Result<Vec<PathBuf>, String> {
    saved_roots().map_err(describe_error)
}

fn saved_roots() -> Result<Vec<PathBuf>> {
    load_roots(&open_store(&default_store_path()?)?)
}
