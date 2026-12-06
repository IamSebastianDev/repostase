use anyhow::Result;

use super::open_store::Store;

/// One point of the disk usage chart.
#[derive(Debug, PartialEq, Eq)]
pub struct ScanSummary {
    pub scan_id: i64,
    pub scanned_at: i64,
    pub repos: u64,
    pub total_bytes: u64,
    pub regenerable_bytes: u64,
}

/// Every stored scan, oldest first.
pub fn scan_history(store: &Store) -> Result<Vec<ScanSummary>> {
    let mut statement = store.connection.prepare(
        "SELECT scans.id, scans.scanned_at, COUNT(repo_stats.repo_id),
                COALESCE(SUM(git_bytes + source_bytes + other_bytes + regenerable_bytes), 0),
                COALESCE(SUM(regenerable_bytes), 0)
         FROM scans LEFT JOIN repo_stats ON repo_stats.scan_id = scans.id
         GROUP BY scans.id
         ORDER BY scans.scanned_at, scans.id",
    )?;

    let summaries = statement
        .query_map([], |row| {
            Ok(ScanSummary {
                scan_id: row.get(0)?,
                scanned_at: row.get(1)?,
                repos: row.get::<_, i64>(2)? as u64,
                total_bytes: row.get::<_, i64>(3)? as u64,
                regenerable_bytes: row.get::<_, i64>(4)? as u64,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;

    Ok(summaries)
}
