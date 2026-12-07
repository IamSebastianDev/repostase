use std::path::PathBuf;

use anyhow::Result;
use rusqlite::{Row, params};
use serde::Serialize;

use super::open_store::Store;
use super::save_scan::join_paths;

/// Totals of one stored scan.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanSummary {
    pub scan_id: i64,
    pub scanned_at: i64,
    pub repos: u64,
    pub total_bytes: u64,
    pub regenerable_bytes: u64,
}

/// Returns the totals of every stored scan of exactly these roots, oldest first.
pub fn scan_history(store: &Store, roots: &[PathBuf]) -> Result<Vec<ScanSummary>> {
    // SQLite does the adding up, so we never load every repository of every scan
    // just to draw a line. `LEFT JOIN` keeps scans that found nothing, and
    // `COALESCE` turns their empty sums into zero.
    let sql = "SELECT scans.id, scans.scanned_at, COUNT(repo_stats.repo_id),
            COALESCE(SUM(git_bytes + source_bytes + other_bytes + regenerable_bytes), 0),
            COALESCE(SUM(regenerable_bytes), 0)
        FROM scans LEFT JOIN repo_stats ON repo_stats.scan_id = scans.id
        WHERE scans.roots = ?1
        GROUP BY scans.id
        ORDER BY scans.scanned_at, scans.id";

    // Collecting into a `Result` stops at the first row that cannot be read.
    let mut statement = store.connection.prepare(sql)?;
    let rows = statement.query_map(params![join_paths(roots)], to_summary)?;
    let summaries = rows.collect::<rusqlite::Result<_>>()?;

    Ok(summaries)
}

/// Reads one row of the history query.
fn to_summary(row: &Row) -> rusqlite::Result<ScanSummary> {
    // Columns are read by position, matching the order of the `SELECT` above.
    Ok(ScanSummary {
        scan_id: row.get(0)?,
        scanned_at: row.get(1)?,
        repos: row.get::<_, i64>(2)? as u64,
        total_bytes: row.get::<_, i64>(3)? as u64,
        regenerable_bytes: row.get::<_, i64>(4)? as u64,
    })
}
