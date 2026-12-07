use std::path::Path;

use anyhow::Result;

use super::run_git::run_git;

/// Work that exists only on this machine. A sweep never touches it, but the user
/// should see it before confirming one.
pub struct WorkingState {
    /// Modified, staged or untracked files that are not committed.
    pub uncommitted_files: u64,
    /// Local commits that no remote has seen.
    pub unpushed: bool,
}

pub fn working_state(repo: &Path) -> Result<WorkingState> {
    // `--porcelain` is git's stable, script-friendly output: one line per change.
    // Unlike the history facts, a failure here is real and bubbles up, because we
    // must not report "nothing uncommitted" when we simply could not look.
    let status = run_git(repo, &["status", "--porcelain"])?;
    let changes = status.split(|&byte| byte == b'\n').filter(|line| !line.is_empty());

    Ok(WorkingState { uncommitted_files: changes.count() as u64, unpushed: has_unpushed_commits(repo) })
}

/// Counts commits reachable from a local branch but from no remote branch.
///
/// A repository without any remote therefore reports all its commits as unpushed,
/// which is true: this machine holds the only copy.
fn has_unpushed_commits(repo: &Path) -> bool {
    let args = ["rev-list", "--branches", "--not", "--remotes", "--count"];

    // Without a first commit there is nothing to count, so a failure means "no".
    let Ok(stdout) = run_git(repo, &args) else {
        return false;
    };

    let count: u64 = String::from_utf8_lossy(&stdout).trim().parse().unwrap_or(0);
    count > 0
}
