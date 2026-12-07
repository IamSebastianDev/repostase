use std::path::PathBuf;

use anyhow::Result;
use serde::Serialize;

use crate::store::{Store, StoredLanguage, StoredRepo, latest_scan, load_roots};
use crate::store::{SweepTotal, sweep_history, swept_repos};
use crate::sweep::{RepoFacts, RepoState, load_plan_config, state_of};

/// A repository with where it stands.
#[derive(Serialize)]
pub struct OverviewRepo {
    // `flatten` puts the statistics next to `state` instead of nesting them.
    #[serde(flatten)]
    pub stats: StoredRepo,
    pub state: RepoState,
}

/// The chosen folders as they were last scanned.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    pub roots: Vec<PathBuf>,
    pub scanned_at: i64,
    pub stale_after_days: i64,
    pub repos: Vec<OverviewRepo>,
    pub languages: Vec<StoredLanguage>,
    /// Bytes freed by every sweep so far.
    pub reclaimed_bytes: u64,
    /// Every sweep that removed something, oldest first.
    pub sweeps: Vec<SweepTotal>,
    /// Folders the last scan was not allowed to read.
    pub unreadable: Vec<PathBuf>,
}

/// Returns the overview of the chosen folders, `None` before their first scan.
pub fn load_overview(store: &Store, now: i64) -> Result<Option<Overview>> {
    let roots = load_roots(store)?;
    let Some(scan) = latest_scan(store, &roots)? else {
        return Ok(None);
    };

    // States are judged now, not at scan time: a repository turns stale by waiting.
    let config = load_plan_config(store)?;
    let swept = swept_repos(store)?;
    let judge = |stats: StoredRepo| {
        let (path, last_activity) = (&stats.path, stats.last_activity);
        let facts = RepoFacts { path, last_activity, has_build_output: stats.has_build_output };
        let state = state_of(&facts, &config, &swept, now);

        OverviewRepo { stats, state }
    };

    let repos = scan.repos.into_iter().map(judge).collect();
    let (scanned_at, languages, unreadable) = (scan.scanned_at, scan.languages, scan.unreadable);

    let sweeps = sweep_history(store)?;
    let reclaimed_bytes = sweeps.iter().map(|sweep| sweep.bytes).sum();
    let stale_after_days = config.stale_after_days;

    Ok(Some(Overview { roots, scanned_at, stale_after_days, repos, languages, reclaimed_bytes, sweeps, unreadable }))
}
