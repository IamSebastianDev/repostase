use std::collections::HashSet;
use std::path::PathBuf;

use super::find_artifacts::Artifact;
use crate::scanner::RepoStats;

const DAY: i64 = 24 * 60 * 60;

/// The knobs of a sweep. The safety invariants are deliberately not among them:
/// settings can make the app more or less eager, never less careful.
pub struct PlanConfig {
    /// A repository is stale once its last activity is older than this.
    pub stale_after_days: i64,
    /// Artifacts touched within this window are assumed to be mid-build.
    pub quiet_window_secs: i64,
    pub pinned: HashSet<PathBuf>,
}

impl Default for PlanConfig {
    /// The defaults from the spec: 90 days to go stale, 10 quiet minutes.
    fn default() -> Self {
        Self { stale_after_days: 90, quiet_window_secs: 10 * 60, pinned: HashSet::new() }
    }
}

/// Why a repository with build output is being left alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkipReason {
    Pinned,
    /// Worked on more recently than the staleness threshold, or with no recorded
    /// activity at all. A repository without a commit is new work, not an
    /// abandoned one.
    Active,
    /// A file inside an artifact changed within the quiet window.
    Building,
}

/// One repository the sweep would clean.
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
///
/// Keeping the plan as data, separate from the deleting, is what makes "review
/// first" possible: the user sees exactly the list that would be acted on.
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
    let mut items = Vec::new();
    let mut skipped = Vec::new();

    // A repository without artifacts has nothing to offer, so it appears in
    // neither list.
    for repo in repos.iter().filter(|repo| !repo.artifacts.is_empty()) {
        match skip_reason(repo, config, now) {
            Some(reason) => skipped.push(to_skipped(repo, reason)),
            None => items.push(to_item(repo)),
        }
    }

    // The biggest wins go on top, where the user looks first.
    items.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.path.cmp(&b.path)));
    skipped.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.path.cmp(&b.path)));

    Plan { items, skipped }
}

/// The first reason to leave a repository alone. The order runs from the user's
/// explicit wish (pinned) to a passing condition (a build in progress), so the
/// reason shown is the most meaningful one.
fn skip_reason(repo: &RepoStats, config: &PlanConfig, now: i64) -> Option<SkipReason> {
    if config.pinned.contains(&repo.path) {
        return Some(SkipReason::Pinned);
    }

    if is_active(repo, now - config.stale_after_days * DAY) {
        return Some(SkipReason::Active);
    }

    if is_building(repo, now - config.quiet_window_secs) {
        return Some(SkipReason::Building);
    }

    None
}

/// Unknown activity counts as active (`is_none_or`): when in doubt, keep.
fn is_active(repo: &RepoStats, stale_before: i64) -> bool {
    repo.last_activity.is_none_or(|activity| activity > stale_before)
}

/// Deleting `target/` under a running compiler breaks the build, so any freshly
/// written file holds the whole repository back.
fn is_building(repo: &RepoStats, quiet_since: i64) -> bool {
    let mut newest_files = repo.artifacts.iter().filter_map(|artifact| artifact.newest_mtime);

    newest_files.any(|mtime| mtime > quiet_since)
}

fn to_item(repo: &RepoStats) -> PlanItem {
    PlanItem {
        path: repo.path.clone(),
        last_activity: repo.last_activity,
        artifacts: repo.artifacts.clone(),
        bytes: repo.sizes.regenerable,
        kept_uncommitted_files: repo.uncommitted_files,
    }
}

fn to_skipped(repo: &RepoStats, reason: SkipReason) -> Skipped {
    Skipped { path: repo.path.clone(), reason, bytes: repo.sizes.regenerable }
}
