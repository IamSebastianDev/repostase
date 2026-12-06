use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};

/// Asks git whether `path` (relative to the repo) is ignored.
///
/// `check-ignore` exits 0 when the path is ignored, 1 when it is not, and
/// anything else on a real failure. Only the first two are answers.
pub fn is_ignored(repo: &Path, path: &Path) -> Result<bool> {
    let status = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["check-ignore", "--quiet", "--"])
        .arg(path)
        .status()
        .context("run git check-ignore")?;

    match status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        other => bail!(
            "git check-ignore failed in {} with {:?}",
            repo.display(),
            other
        ),
    }
}
