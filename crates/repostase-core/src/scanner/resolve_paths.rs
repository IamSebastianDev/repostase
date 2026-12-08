use std::path::PathBuf;

use anyhow::{Context, Result};

/// Turns the given paths into absolute ones, failing on any that is unavailable.
pub fn resolve_paths(paths: &[PathBuf]) -> Result<Vec<PathBuf>> {
    // Snapshots and manifests are looked up by path, so `.` and `~/dev/../dev` have
    // to end up as the same repository.
    paths.iter().map(|path| path.canonicalize().with_context(|| format!("unavailable: {}", path.display()))).collect()
}
