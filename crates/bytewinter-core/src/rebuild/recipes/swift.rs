use std::path::Path;

use crate::rebuild::rebuild_step::RebuildStep;

/// Rebuilds a Swift package.
pub fn swift_recipe(_repo: &Path, artifact: &Path) -> Vec<RebuildStep> {
    let folder = artifact.parent().unwrap_or(Path::new(""));

    vec![RebuildStep::new(folder, "swift", &["build"])]
}
