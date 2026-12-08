use std::path::{Path, PathBuf};

use anyhow::Result;
use serde::Serialize;

use super::find_losses::{Loss, find_losses};
use super::removal_blocker::removal_blocker;
use crate::size::measure_tree;
use crate::store::Store;
use crate::sweep::load_plan_config;

/// What deleting a repository would do, shown before it is confirmed.
#[derive(Debug, Serialize)]
pub struct RemovalPreview {
    pub path: PathBuf,
    /// Everything in the folder.
    pub bytes: u64,
    pub losses: Vec<Loss>,
    /// Why it cannot be deleted.
    pub blocked: Option<String>,
}

/// Looks at a repository the user wants to delete.
pub fn preview_removal(store: &Store, repo: &Path) -> Result<RemovalPreview> {
    let blocked = removal_blocker(store, repo)?;
    let allowlist = load_plan_config(store)?.allowlist;
    let losses = find_losses(repo, &allowlist);
    let bytes = measure_tree(repo, &[]).bytes;

    Ok(RemovalPreview { path: repo.to_path_buf(), bytes, losses, blocked })
}
