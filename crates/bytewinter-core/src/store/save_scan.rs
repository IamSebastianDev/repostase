use std::path::PathBuf;

use anyhow::Result;
use rusqlite::{Transaction, params};

use super::open_store::Store;
use crate::scanner::{RepoStats, ScanReport};

// SQLite only knows signed integers, hence the `as i64` casts in this file. No
// disk is anywhere near large enough to overflow them.

/// Stores a scan as a new snapshot and returns its id.
pub fn save_scan(store: &mut Store, report: &ScanReport) -> Result<i64> {
    // Snapshots are only ever added, which is what lets the history chart look back
    // in time. One transaction makes sure it never shows half a scan.
    let transaction = store.connection.transaction()?;
    let scan_id = insert_scan(&transaction, report)?;

    for repo in &report.repos {
        let repo_id = find_or_insert_repo(&transaction, repo)?;

        insert_stats(&transaction, scan_id, repo_id, repo)?;
        insert_languages(&transaction, scan_id, repo_id, repo)?;
        insert_artifacts(&transaction, scan_id, repo_id, repo)?;
    }

    // Without the commit the transaction rolls back when it goes out of scope.
    transaction.commit()?;
    Ok(scan_id)
}

/// Writes paths the way a scan records them.
pub(super) fn join_paths(paths: &[PathBuf]) -> String {
    // A line per path is enough: roots are only ever compared as a whole, to tell
    // which snapshots belong to the folders chosen now.
    let paths: Vec<String> = paths.iter().map(|path| path.display().to_string()).collect();

    paths.join("\n")
}

/// Inserts the scan itself and returns its id.
fn insert_scan(transaction: &Transaction, report: &ScanReport) -> Result<i64> {
    let sql = "INSERT INTO scans (scanned_at, roots, unreadable) VALUES (?1, ?2, ?3)";
    let (roots, unreadable) = (join_paths(&report.roots), join_paths(&report.unreadable));
    transaction.execute(sql, params![report.scanned_at, roots, unreadable])?;

    Ok(transaction.last_insert_rowid())
}

/// Returns the id of the repository, inserting it on first sight.
pub(super) fn find_or_insert_repo(transaction: &Transaction, repo: &RepoStats) -> Result<i64> {
    // A repository keeps its id across scans, identified by its path. That links
    // its snapshots into a history.
    let path = repo.path.display().to_string();
    transaction.execute("INSERT OR IGNORE INTO repos (path) VALUES (?1)", params![path])?;

    let sql = "SELECT id FROM repos WHERE path = ?1";
    let id = transaction.query_row(sql, params![path], |row| row.get(0))?;

    Ok(id)
}

/// Inserts the statistics of one repository.
pub(super) fn insert_stats(transaction: &Transaction, scan_id: i64, repo_id: i64, repo: &RepoStats) -> Result<()> {
    let sql = "INSERT INTO repo_stats (scan_id, repo_id, last_commit, last_activity, commits, branches,
            uncommitted_files, unpushed, git_bytes, source_bytes, other_bytes, regenerable_bytes, files, lines)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)";

    let values = params![
        scan_id,
        repo_id,
        repo.last_commit,
        repo.last_activity,
        repo.commits as i64,
        repo.branches as i64,
        repo.uncommitted_files as i64,
        repo.unpushed,
        repo.sizes.git as i64,
        repo.sizes.source as i64,
        repo.sizes.other as i64,
        repo.sizes.regenerable as i64,
        repo.files as i64,
        repo.lines() as i64,
    ];

    transaction.execute(sql, values)?;
    Ok(())
}

/// Inserts the per-language counts of one repository.
pub(super) fn insert_languages(transaction: &Transaction, scan_id: i64, repo_id: i64, repo: &RepoStats) -> Result<()> {
    let sql = "INSERT INTO repo_languages (scan_id, repo_id, language, files, lines, comments, blanks)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)";

    for language in &repo.languages {
        let (files, lines) = (language.files as i64, language.lines as i64);
        let (comments, blanks) = (language.comments as i64, language.blanks as i64);
        transaction.execute(sql, params![scan_id, repo_id, language.name, files, lines, comments, blanks])?;
    }

    Ok(())
}

/// Inserts the artifacts found in one repository.
pub(super) fn insert_artifacts(transaction: &Transaction, scan_id: i64, repo_id: i64, repo: &RepoStats) -> Result<()> {
    let sql = "INSERT INTO repo_artifacts (scan_id, repo_id, path, ecosystem, bytes) VALUES (?1, ?2, ?3, ?4, ?5)";

    for artifact in &repo.artifacts {
        let path = artifact.path.display().to_string();
        let bytes = artifact.bytes as i64;
        transaction.execute(sql, params![scan_id, repo_id, path, artifact.ecosystem, bytes])?;
    }

    Ok(())
}
