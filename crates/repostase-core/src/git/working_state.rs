use std::path::Path;

use anyhow::Result;

use super::run_git::run_git;

/// Work that exists only on this machine.
pub struct WorkingState {
    /// Modified, staged or untracked files that are not committed.
    pub uncommitted_files: u64,
    /// Whether there are local commits no remote has seen.
    pub unpushed: bool,
}

/// Reads the uncommitted and unpushed work of a repository.
pub fn working_state(repo: &Path) -> Result<WorkingState> {
    // A sweep never touches this work, but the user should see it before they
    // confirm one. `--porcelain` is git's stable output for scripts, one line per
    // change. A failure bubbles up here, because we must not report "nothing
    // uncommitted" when we simply could not look.
    let status = run_git(repo, &["status", "--porcelain"])?;
    let changes = status.split(|&byte| byte == b'\n').filter(|line| !line.is_empty());

    Ok(WorkingState { uncommitted_files: changes.count() as u64, unpushed: has_unpushed_commits(repo) })
}

/// Returns whether any local branch has commits that no remote branch contains.
fn has_unpushed_commits(repo: &Path) -> bool {
    // Without any remote, every commit counts as unpushed. That is intended: this
    // machine holds the only copy. A failure means there is no commit yet.
    let args = ["rev-list", "--branches", "--not", "--remotes", "--count"];
    let Ok(stdout) = run_git(repo, &args) else {
        return false;
    };

    let count: u64 = String::from_utf8_lossy(&stdout).trim().parse().unwrap_or(0);
    count > 0
}
