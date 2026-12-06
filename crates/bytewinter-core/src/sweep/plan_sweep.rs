use std::collections::HashSet;
use std::path::PathBuf;

use super::find_artifacts::Artifact;
use crate::scanner::RepoStats;

const DAY: i64 = 24 * 60 * 60;

/// The knobs of a sweep. The safety invariants are not among them.
pub struct PlanConfig {
    /// A repository is stale once its last activity is older than this.
    pub stale_after_days: i64,
    /// Artifacts touched within this window are assumed to be mid-build.
    pub quiet_window_secs: i64,
    pub pinned: HashSet<PathBuf>,
}

impl Default for PlanConfig {
    fn default() -> Self {
        Self {
            stale_after_days: 90,
            quiet_window_secs: 10 * 60,
            pinned: HashSet::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkipReason {
    Pinned,
    /// Worked on more recently than the staleness threshold, or with no
    /// recorded activity at all (a repository without a commit is new work,
    /// not an abandoned one).
    Active,
    /// A file inside an artifact changed within the quiet window.
    Building,
}

pub struct PlanItem {
    pub path: PathBuf,
    pub last_activity: Option<i64>,
    pub artifacts: Vec<Artifact>,
    pub bytes: u64,
    /// Uncommitted files stay untouched; the review shows them as "kept".
    pub kept_uncommitted_files: u64,
}

pub struct Skipped {
    pub path: PathBuf,
    pub reason: SkipReason,
    pub bytes: u64,
}

/// What a sweep would do right now. Nothing is deleted by computing it.
pub struct Plan {
    pub items: Vec<PlanItem>,
    pub skipped: Vec<Skipped>,
}

impl Plan {
    pub fn reclaimable_bytes(&self) -> u64 {
        self.items.iter().map(|item| item.bytes).sum()
    }
}

/// Splits the repositories that hold regenerable artifacts into those a sweep
/// would clean and those it must leave alone, largest first.
pub fn plan_sweep(repos: &[RepoStats], config: &PlanConfig, now: i64) -> Plan {
    let (mut items, mut skipped) = (vec![], vec![]);

    for repo in repos.iter().filter(|repo| !repo.artifacts.is_empty()) {
        let bytes = repo.sizes.regenerable;
        match skip_reason(repo, config, now) {
            Some(reason) => skipped.push(Skipped {
                path: repo.path.clone(),
                reason,
                bytes,
            }),
            None => items.push(PlanItem {
                path: repo.path.clone(),
                last_activity: repo.last_activity,
                artifacts: repo.artifacts.clone(),
                bytes,
                kept_uncommitted_files: repo.uncommitted_files,
            }),
        }
    }

    items.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.path.cmp(&b.path)));
    skipped.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.path.cmp(&b.path)));
    Plan { items, skipped }
}

/// The first reason to leave a repository alone, in order of how final it is.
fn skip_reason(repo: &RepoStats, config: &PlanConfig, now: i64) -> Option<SkipReason> {
    let stale_before = now - config.stale_after_days * DAY;
    let quiet_since = now - config.quiet_window_secs;

    let pinned = config.pinned.contains(&repo.path);
    let active = repo
        .last_activity
        .is_none_or(|activity| activity > stale_before);
    let building = repo.artifacts.iter().any(|artifact| {
        artifact
            .newest_mtime
            .is_some_and(|mtime| mtime > quiet_since)
    });

    [
        (pinned, SkipReason::Pinned),
        (active, SkipReason::Active),
        (building, SkipReason::Building),
    ]
    .into_iter()
    .find_map(|(hit, reason)| hit.then_some(reason))
}
