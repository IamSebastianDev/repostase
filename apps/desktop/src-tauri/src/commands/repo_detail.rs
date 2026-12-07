use std::path::{Path, PathBuf};

use anyhow::Result;
use bytewinter_core::store::{self, RepoDetail, default_store_path, load_roots, open_store};

use super::describe_error::describe_error;

/// Returns the details of one repository, `null` if the latest scan lacks it.
#[tauri::command(async)]
pub fn repo_detail(repo: PathBuf) -> Result<Option<RepoDetail>, String> {
    read(&repo).map_err(describe_error)
}

fn read(repo: &Path) -> Result<Option<RepoDetail>> {
    let store = open_store(&default_store_path()?)?;
    let roots = load_roots(&store)?;

    store::repo_detail(&store, &roots, repo)
}
