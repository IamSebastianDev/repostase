use std::path::Path;

use crate::rebuild::rebuild_step::RebuildStep;

/// Rebuilds a Gradle project.
pub fn gradle_recipe(repo: &Path, artifact: &Path) -> Vec<RebuildStep> {
    // The wrapper pins the Gradle version of the project, so we prefer it. It is a
    // shell script, run through `sh` so it works without the executable bit.
    let folder = artifact.parent().unwrap_or(Path::new(""));
    if repo.join(folder).join("gradlew").is_file() {
        return vec![RebuildStep::new(folder, "sh", &["gradlew", "build"])];
    }

    vec![RebuildStep::new(folder, "gradle", &["build"])]
}
