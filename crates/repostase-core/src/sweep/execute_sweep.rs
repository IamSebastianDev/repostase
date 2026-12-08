use std::path::PathBuf;

use anyhow::{Result, bail};
use serde::Serialize;

use super::find_artifacts::Artifact;
use super::is_safe_to_delete::is_safe_to_delete;
use super::plan_sweep::{Plan, PlanConfig, PlanItem, SkipReason, plan_sweep};
use crate::disk::remove_tree;
use crate::job::{Job, Progress};
use crate::rebuild::rebuild_steps;
use crate::scanner::scan_repo;
use crate::size::measure_tree;
use crate::store::{LogEntry, Manifest, ManifestArtifact, Store, begin_sweep, log_removal, save_manifest};

/// What to sweep.
pub struct SweepRequest<'a> {
    pub roots: &'a [PathBuf],
    /// The plan that was reviewed. Nothing outside of it is removed.
    pub plan: &'a Plan,
    pub config: &'a PlanConfig,
    pub now: i64,
    pub job: &'a Job<'a>,
}

/// A repository or directory the sweep did not finish.
#[derive(Debug, Serialize)]
pub struct Refusal {
    pub path: PathBuf,
    pub reason: String,
    /// Bytes given back before the removal failed. 0 if nothing was deleted.
    pub freed: u64,
}

/// What a sweep actually did.
#[derive(Debug, Default, Serialize)]
pub struct SweepOutcome {
    pub removed: Vec<LogEntry>,
    pub refused: Vec<Refusal>,
}

impl SweepOutcome {
    /// Bytes given back to the disk.
    pub fn freed_bytes(&self) -> u64 {
        let removed: u64 = self.removed.iter().map(|entry| entry.bytes).sum();
        let partly: u64 = self.refused.iter().map(|refusal| refusal.freed).sum();

        removed + partly
    }
}

/// Deletes the build output listed in the plan, permanently.
pub fn execute_sweep(store: &Store, request: &SweepRequest) -> Result<SweepOutcome> {
    let sweep_id = begin_sweep(store, request.now)?;
    let mut outcome = SweepOutcome::default();

    let total = request.plan.items.len();

    for (index, item) in request.plan.items.iter().enumerate() {
        // Cancelling takes effect between repositories, so none is left half swept.
        if request.job.is_cancelled() {
            break;
        }

        sweep_repo(store, sweep_id, item, request, &mut outcome)?;
        (request.job.on_progress)(Progress { done: index + 1, total, path: &item.path });
    }

    Ok(outcome)
}

/// Sweeps one repository of the plan.
fn sweep_repo(
    store: &Store,
    sweep_id: i64,
    item: &PlanItem,
    request: &SweepRequest,
    outcome: &mut SweepOutcome,
) -> Result<()> {
    // The plan may be minutes or days old, so the repository is judged again, now.
    // Whatever is wrong with it only stops this repository, not the whole sweep.
    let confirmed = match confirm_targets(item, request) {
        Ok(confirmed) => confirmed,
        Err(error) => {
            outcome.refused.push(Refusal { path: item.path.clone(), reason: format!("{error:#}"), freed: 0 });
            return Ok(());
        }
    };

    // Set aside anything the final guard rejects.
    let is_safe = |artifact: &Artifact| is_safe_to_delete(&item.path, &item.path.join(&artifact.path), request.roots);
    let (targets, unsafe_targets): (Vec<_>, Vec<_>) = confirmed.into_iter().partition(is_safe);
    for artifact in unsafe_targets {
        let reason = "failed the final safety check".to_owned();
        outcome.refused.push(Refusal { path: item.path.join(artifact.path), reason, freed: 0 });
    }

    if targets.is_empty() {
        return Ok(());
    }

    // The manifest is written before anything is deleted: afterwards, the facts it
    // is built from (profiles, lockfiles) may no longer be there.
    let manifest = Manifest {
        artifacts: targets.iter().map(to_manifest_artifact).collect(),
        steps: rebuild_steps(&item.path, &targets, &request.config.allowlist),
    };
    save_manifest(store, sweep_id, &item.path, &manifest)?;

    // Permanent deletion rather than the Trash: the content can be rebuilt, and the
    // point is to free the space.
    for artifact in targets {
        let path = item.path.join(&artifact.path);
        let failure = remove_tree(&path).err();

        // A removal that fails has usually deleted some of the folder already. That
        // space is free all the same, so it is measured and logged.
        let left = failure.as_ref().map_or(0, |_| measure_tree(&path, &[]).bytes);
        let freed = artifact.bytes.saturating_sub(left);
        let entry = LogEntry { repo: item.path.clone(), path: artifact.path, bytes: freed, removed_at: request.now };

        if failure.is_none() || freed > 0 {
            log_removal(store, sweep_id, &entry)?;
        }
        match failure {
            Some(error) => outcome.refused.push(Refusal { path, reason: error.to_string(), freed }),
            None => outcome.removed.push(entry),
        }
    }

    Ok(())
}

/// Returns the reviewed artifacts that may still be removed right now.
fn confirm_targets(item: &PlanItem, request: &SweepRequest) -> Result<Vec<Artifact>> {
    // Scanning and planning again means every invariant is checked by the same code
    // that built the plan, against the disk as it is at this moment.
    let fresh = scan_repo(&item.path, &request.config.allowlist)?;
    let current = plan_sweep(std::slice::from_ref(&fresh), request.config, request.now);

    if let Some(skipped) = current.skipped.first() {
        bail!("{} since the review", describe(skipped.reason));
    }
    let Some(current_item) = current.items.into_iter().chain(current.active).next() else {
        bail!("nothing left to remove");
    };
    // Picking an active repository is a decision. One that was stale when picked and
    // has been worked on since was never decided about.
    if current_item.active && !item.active {
        bail!("became active since the review");
    }

    // Only what the user saw is removed. Output that appeared after the review
    // waits for the next plan.
    let was_reviewed = |artifact: &Artifact| item.artifacts.iter().any(|reviewed| reviewed.path == artifact.path);

    Ok(current_item.artifacts.into_iter().filter(was_reviewed).collect())
}

/// Describes why a repository is no longer eligible.
fn describe(reason: SkipReason) -> &'static str {
    match reason {
        SkipReason::Pinned => "pinned",
        SkipReason::Building => "started building",
    }
}

/// Converts an artifact into its manifest record.
fn to_manifest_artifact(artifact: &Artifact) -> ManifestArtifact {
    ManifestArtifact { path: artifact.path.clone(), ecosystem: artifact.ecosystem.clone(), bytes: artifact.bytes }
}
