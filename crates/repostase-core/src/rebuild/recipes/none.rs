use std::path::Path;

use crate::rebuild::rebuild_step::RebuildStep;

/// For folders that no command is known to recreate.
pub fn no_recipe(_repo: &Path, _artifact: &Path) -> Vec<RebuildStep> {
    Vec::new()
}
