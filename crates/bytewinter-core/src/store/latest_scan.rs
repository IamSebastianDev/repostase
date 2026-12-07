use std::path::PathBuf;

use anyhow::Result;
use rusqlite::{OptionalExtension, Row, params};
use serde::Serialize;

use super::open_store::Store;
use super::save_scan::join_paths;
use crate::size::SizeBreakdown;

/// A repository as the latest snapshot has it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StoredRepo {
    pub path: PathBuf,
    pub last_activity: Option<i64>,
    pub sizes: SizeBreakdown,
    pub files: u64,
    pub lines: u64,
    pub has_build_output: bool,
    /// Kinds of build output found, such as "Rust".
    pub ecosystems: Vec<String>,
}

/// Lines of one language across all repositories.
#[derive(Serialize)]
pub struct StoredLanguage {
    pub name: String,
    pub lines: u64,
}

/// One snapshot, read back.
pub struct StoredScan {
    pub scanned_at: i64,
    /// Most build output first.
    pub repos: Vec<StoredRepo>,
    /// Most lines first.
    pub languages: Vec<StoredLanguage>,
    pub unreadable: Vec<PathBuf>,
}

/// Returns the newest snapshot of exactly these roots.
pub fn latest_scan(store: &Store, roots: &[PathBuf]) -> Result<Option<StoredScan>> {
    let Some((scan_id, scanned_at)) = latest_scan_id(store, roots)? else {
        return Ok(None);
    };

    let repos = stored_repos(store, scan_id)?;
    let languages = stored_languages(store, scan_id)?;
    let unreadable = stored_unreadable(store, scan_id)?;

    Ok(Some(StoredScan { scanned_at, repos, languages, unreadable }))
}

/// Returns the id and time of the newest snapshot of exactly these roots.
pub(super) fn latest_scan_id(store: &Store, roots: &[PathBuf]) -> Result<Option<(i64, i64)>> {
    // The CLI shares the database and may have scanned other folders in between,
    // so the newest scan overall is not necessarily one of ours.
    let sql = "SELECT id, scanned_at FROM scans WHERE roots = ?1 ORDER BY id DESC LIMIT 1";
    let read = |row: &Row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?));
    let found = store.connection.query_row(sql, params![join_paths(roots)], read).optional()?;

    Ok(found)
}

/// Reads the folders one scan could not read.
fn stored_unreadable(store: &Store, scan_id: i64) -> Result<Vec<PathBuf>> {
    let sql = "SELECT unreadable FROM scans WHERE id = ?1";
    let joined: Option<String> = store.connection.query_row(sql, params![scan_id], |row| row.get(0))?;
    let lines = joined.iter().flat_map(|text| text.lines());

    Ok(lines.map(PathBuf::from).collect())
}

/// Reads the repositories of one scan.
fn stored_repos(store: &Store, scan_id: i64) -> Result<Vec<StoredRepo>> {
    let sql = "SELECT path, last_activity, git_bytes, source_bytes, other_bytes, regenerable_bytes, files, lines,
            (SELECT GROUP_CONCAT(DISTINCT ecosystem) FROM repo_artifacts AS artifact
                WHERE artifact.scan_id = repo_stats.scan_id AND artifact.repo_id = repo_stats.repo_id)
        FROM repo_stats JOIN repos ON repos.id = repo_stats.repo_id
        WHERE repo_stats.scan_id = ?1
        ORDER BY regenerable_bytes DESC, path";

    let mut statement = store.connection.prepare(sql)?;
    let rows = statement.query_map(params![scan_id], to_repo)?;
    let repos = rows.collect::<rusqlite::Result<_>>()?;

    Ok(repos)
}

/// Reads one row of the repository query.
fn to_repo(row: &Row) -> rusqlite::Result<StoredRepo> {
    // SQLite only knows signed integers. `bytes` reads one back as unsigned.
    let bytes = |column: usize| row.get::<_, i64>(column).map(|value| value as u64);
    let sizes = SizeBreakdown { git: bytes(2)?, source: bytes(3)?, other: bytes(4)?, regenerable: bytes(5)? };

    // SQLite hands the kinds over as one comma separated string, or nothing.
    let joined: Option<String> = row.get(8)?;
    let mut ecosystems: Vec<String> = joined.iter().flat_map(|names| names.split(',')).map(str::to_owned).collect();
    ecosystems.sort();

    Ok(StoredRepo {
        path: PathBuf::from(row.get::<_, String>(0)?),
        last_activity: row.get(1)?,
        sizes,
        files: bytes(6)?,
        lines: bytes(7)?,
        has_build_output: joined.is_some(),
        ecosystems,
    })
}

/// Adds up the languages of one scan.
fn stored_languages(store: &Store, scan_id: i64) -> Result<Vec<StoredLanguage>> {
    let sql = "SELECT language, SUM(lines) AS total FROM repo_languages
        WHERE scan_id = ?1 GROUP BY language ORDER BY total DESC, language";

    let mut statement = store.connection.prepare(sql)?;
    let to_language = |row: &Row| Ok(StoredLanguage { name: row.get(0)?, lines: row.get::<_, i64>(1)? as u64 });
    let rows = statement.query_map(params![scan_id], to_language)?;
    let languages = rows.collect::<rusqlite::Result<_>>()?;

    Ok(languages)
}
