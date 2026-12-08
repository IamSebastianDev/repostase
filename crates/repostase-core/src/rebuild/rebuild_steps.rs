use std::path::Path;

use super::rebuild_step::RebuildStep;
use crate::sweep::{Artifact, Ecosystem};

/// Returns the steps that recreate the artifacts, in the order to run them. Has to
/// be called while the artifacts still exist.
pub fn rebuild_steps(repo: &Path, artifacts: &[Artifact], allowlist: &[Ecosystem]) -> Vec<RebuildStep> {
    // Several artifacts often share one command (workspace members, or `build/` and
    // `.gradle/`), which only needs to run once.
    let mut steps: Vec<RebuildStep> = Vec::new();
    for artifact in artifacts {
        let Some(ecosystem) = allowlist.iter().find(|ecosystem| ecosystem.name == artifact.ecosystem) else {
            continue;
        };

        for step in (ecosystem.recipe)(repo, &artifact.path) {
            if !steps.contains(&step) {
                steps.push(step);
            }
        }
    }

    // Outer folders first, since inner projects may depend on them. The sort is
    // stable, so steps of the same folder keep the order their recipe gave them.
    steps.sort_by_key(|step| step.directory.components().count());
    steps
}
