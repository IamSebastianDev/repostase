use std::path::Path;

use anyhow::Result;

use super::run_git::run_git;

/// Work that exists only on this machine.
pub struct WorkingState {
    /// Modified, staged or untracked files that are not committed.
    pub uncommitted_files: u64,
    /// Local commits that no remote has seen.
    pub unpushed: bool,
}

pub fn working_state(repo: &Path) -> Result<WorkingState> {
    let status = run_git(repo, &["status", "--porcelain"])?;

    // `--not --remotes` leaves only commits no remote contains. On an unborn
    // HEAD there is nothing to count, which is also what a failure means here.
    let unpushed = run_git(
        repo,
        &["rev-list", "--branches", "--not", "--remotes", "--count"],
    )
    .ok()
    .and_then(|stdout| String::from_utf8_lossy(&stdout).trim().parse::<u64>().ok())
    .is_some_and(|count| count > 0);

    Ok(WorkingState {
        uncommitted_files: status
            .split(|&byte| byte == b'\n')
            .filter(|line| !line.is_empty())
            .count() as u64,
        unpushed,
    })
}
