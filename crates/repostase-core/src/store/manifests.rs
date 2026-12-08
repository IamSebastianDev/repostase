use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use anyhow::Result;
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};

use super::open_store::Store;
use crate::rebuild::RebuildStep;

/// A directory that existed before the sweep.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManifestArtifact {
    pub path: PathBuf,
    pub ecosystem: String,
    pub bytes: u64,
}

/// What a swept repository looked like and how to rebuild it.
#[derive(Debug, PartialEq, Eq)]
pub struct Manifest {
    pub artifacts: Vec<ManifestArtifact>,
    pub steps: Vec<RebuildStep>,
}

/// Stores the manifest of a repository that is about to be swept.
pub fn save_manifest(store: &Store, sweep_id: i64, repo: &Path, manifest: &Manifest) -> Result<()> {
    let sql = "INSERT INTO manifests (sweep_id, repo_path, artifacts, steps) VALUES (?1, ?2, ?3, ?4)";
    let artifacts = serde_json::to_string(&manifest.artifacts)?;
    let steps = serde_json::to_string(&manifest.steps)?;
    store.connection.execute(sql, params![sweep_id, repo.display().to_string(), artifacts, steps])?;

    Ok(())
}

/// Returns the latest manifest of a repository that has not been restored yet.
pub fn pending_manifest(store: &Store, repo: &Path) -> Result<Option<Manifest>> {
    // Only the latest one counts: it describes the state before the last sweep.
    let sql = "SELECT artifacts, steps FROM manifests
        WHERE repo_path = ?1 AND restored_at IS NULL ORDER BY id DESC LIMIT 1";
    let read = |row: &rusqlite::Row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?));
    let found = store.connection.query_row(sql, params![repo.display().to_string()], read).optional()?;

    let Some((artifacts, steps)) = found else {
        return Ok(None);
    };

    Ok(Some(Manifest { artifacts: serde_json::from_str(&artifacts)?, steps: serde_json::from_str(&steps)? }))
}

/// Marks every pending manifest of a repository as restored.
pub fn mark_restored(store: &Store, repo: &Path, now: i64) -> Result<()> {
    let sql = "UPDATE manifests SET restored_at = ?2 WHERE repo_path = ?1 AND restored_at IS NULL";
    store.connection.execute(sql, params![repo.display().to_string(), now])?;

    Ok(())
}

/// Returns when each repository was last restored.
pub fn restore_times(store: &Store) -> Result<HashMap<PathBuf, i64>> {
    let sql = "SELECT repo_path, MAX(restored_at) FROM manifests WHERE restored_at IS NOT NULL GROUP BY repo_path";
    let mut statement = store.connection.prepare(sql)?;
    let rows = statement.query_map([], |row| Ok((PathBuf::from(row.get::<_, String>(0)?), row.get(1)?)))?;
    let times = rows.collect::<rusqlite::Result<_>>()?;

    Ok(times)
}

/// Returns the repositories with a sweep that has not been restored.
pub fn swept_repos(store: &Store) -> Result<HashSet<PathBuf>> {
    let sql = "SELECT DISTINCT repo_path FROM manifests WHERE restored_at IS NULL";
    let mut statement = store.connection.prepare(sql)?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0).map(PathBuf::from))?;
    let repos = rows.collect::<rusqlite::Result<_>>()?;

    Ok(repos)
}
