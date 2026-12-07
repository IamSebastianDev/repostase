use std::path::Path;

use anyhow::Result;
use rusqlite::params;

use super::latest_scan::latest_scan_id;
use super::open_store::Store;
use super::roots::load_roots;
use super::save_rescan::save_rescan;

// `?1` is the folder. Repositories inside it went with it.
const BELOW: &str = "SELECT id FROM repos WHERE path = ?1 OR substr(path, 1, length(?1) + 1) = ?1 || '/'";

/// Drops a deleted repository from the latest snapshot and from what is remembered.
pub fn forget_repo(store: &mut Store, repo: &Path, now: i64) -> Result<()> {
    // A new snapshot without it, so earlier ones stay as they were.
    let roots = load_roots(store)?;
    save_rescan(store, &roots, &[], now)?;
    let path = repo.display().to_string();

    // A repository cloned to the same place later must not pass for a swept one.
    store.connection.execute("DELETE FROM manifests WHERE repo_path = ?1", params![path])?;

    let Some((scan_id, _)) = latest_scan_id(store, &roots)? else {
        return Ok(());
    };
    for table in ["repo_stats", "repo_languages", "repo_artifacts"] {
        let sql = format!("DELETE FROM {table} WHERE scan_id = ?2 AND repo_id IN ({BELOW})");
        store.connection.execute(&sql, params![path, scan_id])?;
    }

    Ok(())
}
