use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use serde::Serialize;

use super::allowlist::allowlist;
use super::ecosystem::Ecosystem;
use super::find_artifacts::{Artifact, KeptArtifact};
use super::rules::Rules;
use crate::scanner::RepoStats;

pub(super) const DAY: i64 = 24 * 60 * 60;

// The safety invariants are deliberately not configurable: settings can make the
// app more or less eager, never less careful.
/// The settings of a sweep.
pub struct PlanConfig {
    /// Days without activity after which a repository is stale.
    pub stale_after_days: i64,
    /// Artifacts touched within this many seconds are assumed to be mid-build.
    pub quiet_window_secs: i64,
    /// Repositories that are never swept.
    pub pinned: HashSet<PathBuf>,
    /// Unix time each repository was last restored.
    pub restored_at: HashMap<PathBuf, i64>,
    /// What counts as build output.
    pub allowlist: Vec<Ecosystem>,
}

impl Default for PlanConfig {
    fn default() -> Self {
        // The defaults from the spec.
        let (pinned, restored_at) = (HashSet::new(), HashMap::new());
        let allowlist = allowlist(&Rules::default());

        Self { stale_after_days: 90, quiet_window_secs: 10 * 60, pinned, restored_at, allowlist }
    }
}

/// Why a repository with build output is left alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SkipReason {
    Pinned,
    /// A file inside an artifact changed within the quiet window.
    Building,
}

/// A repository the sweep would clean.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanItem {
    pub path: PathBuf,
    pub last_activity: Option<i64>,
    pub artifacts: Vec<Artifact>,
    pub bytes: u64,
    /// Uncommitted files, which stay untouched.
    pub kept_uncommitted_files: u64,
    /// Recently worked on, so only swept when the user picks it.
    pub active: bool,
}

/// A repository the sweep would leave alone.
#[derive(Serialize)]
pub struct Skipped {
    pub path: PathBuf,
    pub reason: SkipReason,
    pub bytes: u64,
}

/// Build output of a stale repository that stays.
#[derive(Serialize)]
pub struct Kept {
    pub repo: PathBuf,
    pub artifact: KeptArtifact,
}

// The plan is data, separate from the deleting. That is what makes "review first"
// possible: the user sees exactly the list that would be acted on.
/// What a sweep would do right now.
#[derive(Serialize)]
pub struct Plan {
    /// The stale repositories: what a sweep takes unless told otherwise.
    pub items: Vec<PlanItem>,
    /// Recently worked on, or without any recorded activity.
    pub active: Vec<PlanItem>,
    pub skipped: Vec<Skipped>,
    pub kept: Vec<Kept>,
}

impl Plan {
    /// Bytes the sweep would free.
    pub fn reclaimable_bytes(&self) -> u64 {
        self.items.iter().map(|item| item.bytes).sum()
    }

    // This is the only way an active repository gets into a sweep. Everything that
    // runs unattended takes `items` as it is and so never reaches one.
    /// Narrows the sweep to the picked repositories, active ones included.
    pub fn pick(&mut self, picked: &[PathBuf]) {
        self.items.append(&mut self.active);
        self.items.retain(|item| picked.contains(&item.path));
    }
}

/// Sorts the repositories with artifacts into stale, active and skipped ones,
/// each largest first. Deletes nothing.
pub fn plan_sweep(repos: &[RepoStats], config: &PlanConfig, now: i64) -> Plan {
    let mut items = Vec::new();
    let mut active = Vec::new();
    let mut skipped = Vec::new();
    let mut kept = Vec::new();
    for repo in repos {
        let reason = skip_reason(repo, config, now);
        let stale_before = now - config.stale_after_days * DAY;
        let recent = is_active(&repo.path, repo.last_activity, config, stale_before);

        // Kept folders are only worth explaining where a sweep would otherwise have
        // taken them.
        if reason.is_none() {
            kept.extend(to_kept(repo));
        }

        // A repository without artifacts has nothing to offer, so it appears in
        // neither list.
        if repo.artifacts.is_empty() {
            continue;
        }

        match reason {
            Some(reason) => skipped.push(to_skipped(repo, reason)),
            None if recent => active.push(to_item(repo, true)),
            None => items.push(to_item(repo, false)),
        }
    }

    // The biggest wins go on top, where the user looks first.
    items.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.path.cmp(&b.path)));
    active.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.path.cmp(&b.path)));
    skipped.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.path.cmp(&b.path)));

    Plan { items, active, skipped, kept }
}

/// Returns the first reason to leave a repository alone, if there is one.
fn skip_reason(repo: &RepoStats, config: &PlanConfig, now: i64) -> Option<SkipReason> {
    // The order runs from the user's explicit wish to a passing condition, so the
    // reason shown is the most meaningful one.
    if config.pinned.contains(&repo.path) {
        return Some(SkipReason::Pinned);
    }

    if is_building(repo, now - config.quiet_window_secs) {
        return Some(SkipReason::Building);
    }

    None
}

/// Returns whether the repository was worked on or restored since `stale_before`.
pub(super) fn is_active(path: &Path, last_activity: Option<i64>, config: &PlanConfig, stale_before: i64) -> bool {
    // Unknown activity counts as active: a repository without a commit is new work,
    // not an abandoned one. When in doubt, keep.
    let Some(activity) = last_activity else {
        return true;
    };

    // Rebuilding changes no tracked file. Without counting the restore as activity,
    // the next scheduled sweep would delete what the user just asked to have back.
    let restored = config.restored_at.get(path).copied().unwrap_or(0);

    activity.max(restored) > stale_before
}

/// Returns whether any artifact was written to since `quiet_since`.
fn is_building(repo: &RepoStats, quiet_since: i64) -> bool {
    // Deleting `target/` under a running compiler breaks the build, so one fresh
    // file holds the whole repository back.
    let mut newest_files = repo.artifacts.iter().filter_map(|artifact| artifact.newest_mtime);

    newest_files.any(|mtime| mtime > quiet_since)
}

/// Builds the plan entry of a repository to clean.
fn to_item(repo: &RepoStats, active: bool) -> PlanItem {
    PlanItem {
        path: repo.path.clone(),
        last_activity: repo.last_activity,
        artifacts: repo.artifacts.clone(),
        bytes: repo.sizes.regenerable,
        kept_uncommitted_files: repo.uncommitted_files,
        active,
    }
}

/// Builds the plan entry of a repository to skip.
fn to_skipped(repo: &RepoStats, reason: SkipReason) -> Skipped {
    Skipped { path: repo.path.clone(), reason, bytes: repo.sizes.regenerable }
}

/// Builds the plan entries of the folders a repository keeps.
fn to_kept(repo: &RepoStats) -> impl Iterator<Item = Kept> {
    repo.kept.iter().map(|artifact| Kept { repo: repo.path.clone(), artifact: artifact.clone() })
}
