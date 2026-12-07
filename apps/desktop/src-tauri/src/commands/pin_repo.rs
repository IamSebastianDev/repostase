use std::path::{Path, PathBuf};

use anyhow::Result;
use bytewinter_core::store::{default_store_path, open_store, set_pinned};

use super::describe_error::describe_error;

/// Pins a repository, or lets go of it again.
#[tauri::command]
pub fn pin_repo(repo: PathBuf, pinned: bool) -> Result<(), String> {
    write(&repo, pinned).map_err(describe_error)
}

fn write(repo: &Path, pinned: bool) -> Result<()> {
    set_pinned(&open_store(&default_store_path()?)?, repo, pinned)
}
