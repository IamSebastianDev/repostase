use std::collections::HashSet;
use std::path::{Path, PathBuf};

use serde::Serialize;

use super::plan_sweep::{DAY, PlanConfig, is_active};
use crate::scanner::RepoStats;

/// Where a repository stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RepoState {
    Active,
    Stale,
    Pinned,
    /// Its build output was removed and can be restored.
    Swept,
}

// A fresh scan and a stored snapshot both know these three things, so both can be
// judged by the same rules.
/// What the state of a repository depends on.
pub struct RepoFacts<'a> {
    pub path: &'a Path,
    pub last_activity: Option<i64>,
    pub has_build_output: bool,
}

/// Returns the state of a scanned repository. `swept` holds those with an open manifest.
pub fn repo_state(repo: &RepoStats, config: &PlanConfig, swept: &HashSet<PathBuf>, now: i64) -> RepoState {
    let has_build_output = !repo.artifacts.is_empty();
    let facts = RepoFacts { path: &repo.path, last_activity: repo.last_activity, has_build_output };

    state_of(&facts, config, swept, now)
}

/// Returns the state of a repository from its facts.
pub fn state_of(repo: &RepoFacts, config: &PlanConfig, swept: &HashSet<PathBuf>, now: i64) -> RepoState {
    if config.pinned.contains(repo.path) {
        return RepoState::Pinned;
    }

    // Someone may have rebuilt by hand since the sweep. With build output back on
    // disk there is nothing to restore, whatever the manifest says.
    if !repo.has_build_output && swept.contains(repo.path) {
        return RepoState::Swept;
    }

    if is_active(repo.path, repo.last_activity, config, now - config.stale_after_days * DAY) {
        return RepoState::Active;
    }

    RepoState::Stale
}
