use anyhow::Result;
use rusqlite::{Transaction, params};

use super::open_store::Store;
use crate::scanner::{RepoStats, ScanReport};

/// Stores a scan as a new snapshot and returns its id.
///
/// Snapshots are only ever added, never updated, which is what lets the history
/// chart look back in time. Everything happens in one transaction: if anything
/// fails, nothing is written, so the chart never shows half a scan.
pub fn save_scan(store: &mut Store, report: &ScanReport) -> Result<i64> {
    let transaction = store.connection.transaction()?;
    let scan_id = insert_scan(&transaction, report)?;

    for repo in &report.repos {
        let repo_id = find_or_insert_repo(&transaction, repo)?;

        insert_stats(&transaction, scan_id, repo_id, repo)?;
        insert_languages(&transaction, scan_id, repo_id, repo)?;
        insert_artifacts(&transaction, scan_id, repo_id, repo)?;
    }

    // Without this line the transaction rolls back when it goes out of scope.
    transaction.commit()?;
    Ok(scan_id)
}

fn insert_scan(transaction: &Transaction, report: &ScanReport) -> Result<i64> {
    // The roots are only kept as a record of what was scanned, so a line per root
    // is enough for now. They get their own table once settings manage them.
    let roots: Vec<String> = report.roots.iter().map(|root| root.display().to_string()).collect();

    let sql = "INSERT INTO scans (scanned_at, roots) VALUES (?1, ?2)";
    transaction.execute(sql, params![report.scanned_at, roots.join("\n")])?;

    Ok(transaction.last_insert_rowid())
}

/// A repository keeps the same id across scans, identified by its path. That is
/// what links its snapshots into a history.
fn find_or_insert_repo(transaction: &Transaction, repo: &RepoStats) -> Result<i64> {
    let path = repo.path.display().to_string();
    transaction.execute("INSERT OR IGNORE INTO repos (path) VALUES (?1)", params![path])?;

    let sql = "SELECT id FROM repos WHERE path = ?1";
    let id = transaction.query_row(sql, params![path], |row| row.get(0))?;

    Ok(id)
}

// SQLite only knows signed integers, hence the `as i64` casts below. No disk is
// anywhere near large enough to overflow them.

fn insert_stats(transaction: &Transaction, scan_id: i64, repo_id: i64, repo: &RepoStats) -> Result<()> {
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

fn insert_languages(transaction: &Transaction, scan_id: i64, repo_id: i64, repo: &RepoStats) -> Result<()> {
    let sql = "INSERT INTO repo_languages (scan_id, repo_id, language, files, lines) VALUES (?1, ?2, ?3, ?4, ?5)";

    for language in &repo.languages {
        let (files, lines) = (language.files as i64, language.lines as i64);
        transaction.execute(sql, params![scan_id, repo_id, language.name, files, lines])?;
    }

    Ok(())
}

fn insert_artifacts(transaction: &Transaction, scan_id: i64, repo_id: i64, repo: &RepoStats) -> Result<()> {
    let sql = "INSERT INTO repo_artifacts (scan_id, repo_id, path, ecosystem, bytes) VALUES (?1, ?2, ?3, ?4, ?5)";

    for artifact in &repo.artifacts {
        let path = artifact.path.display().to_string();
        let bytes = artifact.bytes as i64;
        transaction.execute(sql, params![scan_id, repo_id, path, artifact.ecosystem, bytes])?;
    }

    Ok(())
}
