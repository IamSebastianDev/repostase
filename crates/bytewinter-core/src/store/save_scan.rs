use anyhow::Result;
use rusqlite::params;

use super::open_store::Store;
use crate::scanner::{RepoStats, ScanReport};

/// Stores a scan as a new snapshot and returns its id. One transaction: a
/// snapshot is either complete or absent.
pub fn save_scan(store: &mut Store, report: &ScanReport) -> Result<i64> {
    let transaction = store.connection.transaction()?;

    let roots = report
        .roots
        .iter()
        .map(|root| root.display().to_string())
        .collect::<Vec<_>>()
        .join("\n");
    transaction.execute(
        "INSERT INTO scans (scanned_at, roots) VALUES (?1, ?2)",
        params![report.scanned_at, roots],
    )?;
    let scan_id = transaction.last_insert_rowid();

    for repo in &report.repos {
        let path = repo.path.display().to_string();
        transaction.execute(
            "INSERT OR IGNORE INTO repos (path) VALUES (?1)",
            params![path],
        )?;
        let repo_id: i64 = transaction.query_row(
            "SELECT id FROM repos WHERE path = ?1",
            params![path],
            |row| row.get(0),
        )?;

        insert_stats(&transaction, scan_id, repo_id, repo)?;

        for language in &repo.languages {
            transaction.execute(
                "INSERT INTO repo_languages (scan_id, repo_id, language, files, lines) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![scan_id, repo_id, language.name, language.files as i64, language.lines as i64],
            )?;
        }

        for artifact in &repo.artifacts {
            transaction.execute(
                "INSERT INTO repo_artifacts (scan_id, repo_id, path, ecosystem, bytes) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![scan_id, repo_id, artifact.path.display().to_string(), artifact.ecosystem, artifact.bytes as i64],
            )?;
        }
    }

    transaction.commit()?;
    Ok(scan_id)
}

fn insert_stats(
    transaction: &rusqlite::Transaction,
    scan_id: i64,
    repo_id: i64,
    repo: &RepoStats,
) -> Result<()> {
    transaction.execute(
        "INSERT INTO repo_stats (scan_id, repo_id, last_commit, last_activity, commits, branches, uncommitted_files,
            unpushed, git_bytes, source_bytes, other_bytes, regenerable_bytes, files, lines)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
        params![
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
        ],
    )?;
    Ok(())
}
