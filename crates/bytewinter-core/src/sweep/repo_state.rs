use std::collections::HashSet;
use std::path::PathBuf;

use super::plan_sweep::{DAY, PlanConfig, is_active};
use crate::scanner::RepoStats;

/// Where a repository stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RepoState {
    Active,
    Stale,
    Pinned,
    /// Its build output was removed and can be restored.
    Swept,
}

/// Returns the state of a repository. `swept` holds those with an open manifest.
pub fn repo_state(repo: &RepoStats, config: &PlanConfig, swept: &HashSet<PathBuf>, now: i64) -> RepoState {
    if config.pinned.contains(&repo.path) {
        return RepoState::Pinned;
    }

    // Someone may have rebuilt by hand since the sweep. With build output back on
    // disk there is nothing to restore, whatever the manifest says.
    if repo.artifacts.is_empty() && swept.contains(&repo.path) {
        return RepoState::Swept;
    }

    if is_active(repo, config, now - config.stale_after_days * DAY) {
        return RepoState::Active;
    }

    RepoState::Stale
}
