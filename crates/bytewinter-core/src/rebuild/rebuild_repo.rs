use std::path::Path;
use std::sync::atomic::AtomicBool;

use anyhow::{Context, Result};

use super::run_step::{StepStatus, run_step};
use crate::store::{Store, mark_restored, pending_manifest};

/// Which repository to restore.
pub struct RebuildRequest<'a> {
    pub repo: &'a Path,
    /// Set to stop the rebuild.
    pub cancel: &'a AtomicBool,
    pub now: i64,
}

/// How a rebuild ended, if it did not fail.
#[derive(Debug, PartialEq, Eq)]
pub enum RebuildStatus {
    Restored,
    Cancelled,
}

/// Rebuilds a swept repository from its manifest, streaming the output.
pub fn rebuild_repo(store: &Store, request: &RebuildRequest, on_output: &mut dyn FnMut(&str)) -> Result<RebuildStatus> {
    let RebuildRequest { repo, cancel, now } = *request;
    let manifest = pending_manifest(store, repo)?;
    let manifest = manifest.with_context(|| format!("nothing to restore for {}", repo.display()))?;

    // A failing or cancelled step leaves the manifest pending, so the user can try
    // again.
    for step in &manifest.steps {
        on_output(&format!("$ {} {}", step.program, step.args.join(" ")));

        if run_step(repo, step, cancel, on_output)? == StepStatus::Cancelled {
            return Ok(RebuildStatus::Cancelled);
        }
    }

    mark_restored(store, repo, now)?;
    Ok(RebuildStatus::Restored)
}
