use std::path::{Path, PathBuf};

use crate::disk::locked_entry;
use crate::store::{Store, latest_scan, load_roots, pinned_repos};
use anyhow::Result;

/// Returns why `repo` may not be deleted, or `None` if it may.
pub fn removal_blocker(store: &Store, repo: &Path) -> Result<Option<String>> {
    // A symlink would stand for a folder somewhere else.
    let is_folder = repo.symlink_metadata().is_ok_and(|metadata| metadata.is_dir());
    if !is_folder || !repo.join(".git").exists() {
        return Ok(Some("It is not a repository.".to_owned()));
    }

    let resolved = repo.canonicalize()?;
    let roots = load_roots(store)?;
    let resolved_roots: Vec<PathBuf> = roots.iter().filter_map(|root| root.canonicalize().ok()).collect();

    // A scan folder is what the user pointed us at, never something to remove.
    if resolved_roots.iter().any(|root| root.starts_with(&resolved)) {
        return Ok(Some("It is a scan folder, or contains one.".to_owned()));
    }
    if !resolved_roots.iter().any(|root| resolved.starts_with(root)) {
        return Ok(Some("It is outside the scan folders.".to_owned()));
    }

    // Only what the user has seen listed can be asked for.
    let scanned = latest_scan(store, &roots)?.map(|scan| scan.repos).unwrap_or_default();
    if !scanned.iter().any(|known| known.path == repo) {
        return Ok(Some("It is not part of the last scan.".to_owned()));
    }
    // Pinned repositories are never touched: not as a whole, and not in part.
    if pinned_repos(store)?.iter().any(|pin| pin.starts_with(repo) || repo.starts_with(pin)) {
        return Ok(Some("It is pinned, or shares its folder with a pinned repository.".to_owned()));
    }

    Ok(locked_entry(repo).map(|path| format!("No permission to remove {}.", path.display())))
}
