use std::path::{Path, PathBuf};

use anyhow::Result;
use rusqlite::{OptionalExtension, Row, params};
use serde::Serialize;

use super::latest_scan::latest_scan_id;
use super::open_store::Store;

/// One language within a repository.
#[derive(Debug, Serialize)]
pub struct DetailLanguage {
    pub name: String,
    pub files: u64,
    pub lines: u64,
    /// `None` in snapshots from before they were counted.
    pub comments: Option<u64>,
    pub blanks: Option<u64>,
}

/// One build output folder, relative to its repository.
#[derive(Debug, Serialize)]
pub struct DetailArtifact {
    pub path: String,
    pub ecosystem: String,
    pub bytes: u64,
}

// What the list of all repositories does not carry, because it is only ever looked
// at one repository at a time.
/// Everything more the latest snapshot knows about one repository.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RepoDetail {
    pub last_commit: Option<i64>,
    pub commits: u64,
    pub branches: u64,
    pub uncommitted_files: u64,
    pub unpushed: bool,
    /// Most lines first.
    pub languages: Vec<DetailLanguage>,
    /// Largest first.
    pub artifacts: Vec<DetailArtifact>,
}

/// Returns the details of a repository, `None` if the latest snapshot lacks it.
pub fn repo_detail(store: &Store, roots: &[PathBuf], repo: &Path) -> Result<Option<RepoDetail>> {
    let Some((scan_id, _)) = latest_scan_id(store, roots)? else {
        return Ok(None);
    };
    let sql = "SELECT repo_id, last_commit, commits, branches, uncommitted_files, unpushed
        FROM repo_stats JOIN repos ON repos.id = repo_stats.repo_id
        WHERE scan_id = ?1 AND path = ?2";
    let path = repo.display().to_string();
    let found = store.connection.query_row(sql, params![scan_id, path], to_facts).optional()?;
    let Some((repo_id, mut detail)) = found else {
        return Ok(None);
    };

    detail.languages = languages_of(store, scan_id, repo_id)?;
    detail.artifacts = artifacts_of(store, scan_id, repo_id)?;

    Ok(Some(detail))
}

/// Reads the row of the repository, with the lists still to be filled in.
fn to_facts(row: &Row) -> rusqlite::Result<(i64, RepoDetail)> {
    let count = |column: usize| row.get::<_, i64>(column).map(|value| value as u64);
    let detail = RepoDetail {
        last_commit: row.get(1)?,
        commits: count(2)?,
        branches: count(3)?,
        uncommitted_files: count(4)?,
        unpushed: row.get(5)?,
        languages: Vec::new(),
        artifacts: Vec::new(),
    };

    Ok((row.get(0)?, detail))
}

/// Reads the languages of one repository in one scan.
fn languages_of(store: &Store, scan_id: i64, repo_id: i64) -> Result<Vec<DetailLanguage>> {
    let sql = "SELECT language, files, lines, comments, blanks FROM repo_languages
        WHERE scan_id = ?1 AND repo_id = ?2 ORDER BY lines DESC, language";

    let mut statement = store.connection.prepare(sql)?;
    let rows = statement.query_map(params![scan_id, repo_id], to_language)?;
    let languages = rows.collect::<rusqlite::Result<_>>()?;

    Ok(languages)
}

/// Reads one row of the language query.
fn to_language(row: &Row) -> rusqlite::Result<DetailLanguage> {
    let count = |column: usize| row.get::<_, Option<i64>>(column).map(|value| value.map(|value| value as u64));
    let files = row.get::<_, i64>(1)? as u64;
    let lines = row.get::<_, i64>(2)? as u64;

    Ok(DetailLanguage { name: row.get(0)?, files, lines, comments: count(3)?, blanks: count(4)? })
}

/// Reads the build output folders of one repository in one scan.
fn artifacts_of(store: &Store, scan_id: i64, repo_id: i64) -> Result<Vec<DetailArtifact>> {
    let sql = "SELECT path, ecosystem, bytes FROM repo_artifacts
        WHERE scan_id = ?1 AND repo_id = ?2 ORDER BY bytes DESC, path";

    let mut statement = store.connection.prepare(sql)?;
    let to_artifact = |row: &Row| {
        let bytes = row.get::<_, i64>(2)? as u64;
        Ok(DetailArtifact { path: row.get(0)?, ecosystem: row.get(1)?, bytes })
    };
    let rows = statement.query_map(params![scan_id, repo_id], to_artifact)?;
    let artifacts = rows.collect::<rusqlite::Result<_>>()?;

    Ok(artifacts)
}
