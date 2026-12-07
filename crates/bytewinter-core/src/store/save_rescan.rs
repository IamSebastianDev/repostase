use std::path::PathBuf;

use anyhow::Result;
use rusqlite::{OptionalExtension, params};

use super::open_store::Store;
use super::save_scan::{find_or_insert_repo, insert_artifacts, insert_languages, insert_stats, join_paths};
use crate::scanner::RepoStats;

// The new repositories are written first, so "not already in the new scan" picks
// exactly the others. `repo_stats` is copied last, as the other copies ask it.
const CARRY_OVER: [&str; 3] = [
    "INSERT INTO repo_languages (scan_id, repo_id, language, files, lines, comments, blanks)
        SELECT ?2, repo_id, language, files, lines, comments, blanks FROM repo_languages
        WHERE scan_id = ?1 AND repo_id NOT IN (SELECT repo_id FROM repo_stats WHERE scan_id = ?2)",
    "INSERT INTO repo_artifacts SELECT ?2, repo_id, path, ecosystem, bytes FROM repo_artifacts
        WHERE scan_id = ?1 AND repo_id NOT IN (SELECT repo_id FROM repo_stats WHERE scan_id = ?2)",
    "INSERT INTO repo_stats SELECT ?2, repo_id, last_commit, last_activity, commits, branches, uncommitted_files,
            unpushed, git_bytes, source_bytes, other_bytes, regenerable_bytes, files, lines FROM repo_stats
        WHERE scan_id = ?1 AND repo_id NOT IN (SELECT repo_id FROM repo_stats WHERE scan_id = ?2)",
];

/// Adds a snapshot that is the latest one of `roots` with `rescanned` replaced.
pub fn save_rescan(store: &mut Store, roots: &[PathBuf], rescanned: &[RepoStats], now: i64) -> Result<()> {
    let transaction = store.connection.transaction()?;
    let joined = join_paths(roots);
    let sql = "SELECT id FROM scans WHERE roots = ?1 ORDER BY id DESC LIMIT 1";
    let previous: Option<i64> = transaction.query_row(sql, params![joined], |row| row.get(0)).optional()?;

    // Without an earlier scan there is nothing to bring up to date.
    let Some(previous) = previous else {
        return Ok(());
    };

    // Which folders were locked is only learned by walking the roots, so it is
    // carried over.
    let sql = "INSERT INTO scans (scanned_at, roots, unreadable) SELECT ?1, roots, unreadable FROM scans WHERE id = ?2";
    transaction.execute(sql, params![now, previous])?;
    let scan_id = transaction.last_insert_rowid();

    for repo in rescanned {
        let repo_id = find_or_insert_repo(&transaction, repo)?;

        insert_stats(&transaction, scan_id, repo_id, repo)?;
        insert_languages(&transaction, scan_id, repo_id, repo)?;
        insert_artifacts(&transaction, scan_id, repo_id, repo)?;
    }

    for sql in CARRY_OVER {
        transaction.execute(sql, params![previous, scan_id])?;
    }

    transaction.commit()?;
    Ok(())
}
