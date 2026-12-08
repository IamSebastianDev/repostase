use std::path::PathBuf;

use anyhow::Result;
use rusqlite::Row;
use serde::Serialize;

use super::open_store::Store;

/// One folder a sweep removed.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct SweptFolder {
    pub repo: PathBuf,
    /// Relative to the repository root.
    pub path: PathBuf,
    pub bytes: u64,
}

/// What one sweep freed.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SweepTotal {
    pub swept_at: i64,
    pub bytes: u64,
    /// Largest first.
    pub folders: Vec<SweptFolder>,
}

/// Returns every sweep that removed something, oldest first.
pub fn sweep_history(store: &Store) -> Result<Vec<SweepTotal>> {
    // The join leaves out sweeps that were cancelled before removing anything.
    let sql = "SELECT sweeps.id, sweeps.swept_at, repo_path, path, bytes
        FROM sweeps JOIN sweep_items ON sweep_items.sweep_id = sweeps.id
        ORDER BY sweeps.swept_at, sweeps.id, bytes DESC, repo_path, path";

    let mut statement = store.connection.prepare(sql)?;
    let rows = statement.query_map([], to_removal)?;

    // The rows of one sweep arrive together, so each either extends the last total
    // or starts the next one.
    let mut totals: Vec<SweepTotal> = Vec::new();
    let mut current = None;
    for row in rows {
        let (id, swept_at, folder) = row?;
        if current != Some(id) {
            totals.push(SweepTotal { swept_at, bytes: 0, folders: Vec::new() });
            current = Some(id);
        }

        if let Some(total) = totals.last_mut() {
            total.bytes += folder.bytes;
            total.folders.push(folder);
        }
    }

    Ok(totals)
}

/// Reads one removed folder with the sweep it belongs to.
fn to_removal(row: &Row) -> rusqlite::Result<(i64, i64, SweptFolder)> {
    let repo = PathBuf::from(row.get::<_, String>(2)?);
    let path = PathBuf::from(row.get::<_, String>(3)?);
    let bytes = row.get::<_, i64>(4)? as u64;

    Ok((row.get(0)?, row.get(1)?, SweptFolder { repo, path, bytes }))
}
