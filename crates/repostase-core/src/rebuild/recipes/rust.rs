use std::path::Path;

use crate::rebuild::rebuild_step::RebuildStep;

/// Rebuilds the Cargo profiles that `target/` held.
pub fn rust_recipe(repo: &Path, artifact: &Path) -> Vec<RebuildStep> {
    // "Restore" should match what was there, so we look at the profiles before they
    // are deleted. Without either folder, a plain build is the sensible default.
    let folder = artifact.parent().unwrap_or(Path::new(""));
    let release = repo.join(artifact).join("release").is_dir();
    let debug = repo.join(artifact).join("debug").is_dir() || !release;

    let mut steps = Vec::new();
    if debug {
        steps.push(RebuildStep::new(folder, "cargo", &["build"]));
    }
    if release {
        steps.push(RebuildStep::new(folder, "cargo", &["build", "--release"]));
    }

    steps
}
