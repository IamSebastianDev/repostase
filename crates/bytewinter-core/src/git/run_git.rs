use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};

/// Runs `git -C <repo> <args>` and returns its stdout.
///
/// Shelling out to the `git` binary is deliberate: it behaves exactly like the
/// tool the user runs, and a failing command is easy to reproduce by hand.
pub fn run_git(repo: &Path, args: &[&str]) -> Result<Vec<u8>> {
    let output = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(args)
        .output()
        .context("run git")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        bail!(
            "git {} failed in {}: {}",
            args.join(" "),
            repo.display(),
            stderr.trim()
        );
    }

    Ok(output.stdout)
}
