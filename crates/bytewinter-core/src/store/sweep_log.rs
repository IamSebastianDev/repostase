use std::path::{Path, PathBuf};

use anyhow::Result;
use rusqlite::params;
use serde::Serialize;

use super::open_store::Store;

/// One removed directory, as logged.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEntry {
    pub repo: PathBuf,
    /// Relative to the repository root.
    pub path: PathBuf,
    pub bytes: u64,
    pub removed_at: i64,
}

/// Starts a new sweep and returns its id.
pub fn begin_sweep(store: &Store, now: i64) -> Result<i64> {
    store.connection.execute("INSERT INTO sweeps (swept_at) VALUES (?1)", params![now])?;

    Ok(store.connection.last_insert_rowid())
}

/// Records one removed directory.
pub fn log_removal(store: &Store, sweep_id: i64, entry: &LogEntry) -> Result<()> {
    // Each removal is written on its own, right after it happened. If the app dies
    // halfway through a sweep, the log still tells what is gone.
    let sql = "INSERT INTO sweep_items (sweep_id, repo_path, path, bytes, removed_at) VALUES (?1, ?2, ?3, ?4, ?5)";
    let repo = entry.repo.display().to_string();
    let path = entry.path.display().to_string();
    store.connection.execute(sql, params![sweep_id, repo, path, entry.bytes as i64, entry.removed_at])?;

    Ok(())
}

/// Returns every logged removal, oldest first.
pub fn sweep_log(store: &Store) -> Result<Vec<LogEntry>> {
    let sql = "SELECT repo_path, path, bytes, removed_at FROM sweep_items ORDER BY id";
    let mut statement = store.connection.prepare(sql)?;
    let rows = statement.query_map([], |row| {
        let repo = row.get::<_, String>(0)?;
        let path = row.get::<_, String>(1)?;
        let bytes = row.get::<_, i64>(2)? as u64;

        Ok(LogEntry { repo: Path::new(&repo).into(), path: Path::new(&path).into(), bytes, removed_at: row.get(3)? })
    })?;
    let entries = rows.collect::<rusqlite::Result<_>>()?;

    Ok(entries)
}

/// Returns the bytes freed by every sweep so far.
pub fn reclaimed_bytes(store: &Store) -> Result<u64> {
    // `COALESCE` gives zero before the first sweep, when there is nothing to sum.
    let sql = "SELECT COALESCE(SUM(bytes), 0) FROM sweep_items";
    let bytes: i64 = store.connection.query_row(sql, [], |row| row.get(0))?;

    Ok(bytes as u64)
}
