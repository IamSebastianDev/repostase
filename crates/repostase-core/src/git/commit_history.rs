use std::path::Path;

use super::run_git::run_git;

/// Facts from the commit history of a repository.
pub struct CommitHistory {
    /// Unix time of the HEAD commit, `None` without commits.
    pub last_commit: Option<i64>,
    /// Number of commits reachable from HEAD.
    pub commits: u64,
    /// Number of local branches.
    pub branches: u64,
}

/// Reads the commit history of a repository.
pub fn commit_history(repo: &Path) -> CommitHistory {
    // This deliberately cannot fail. Right after `git init` there is no HEAD commit
    // and git reports an error, but for us that is a valid state. So every failure
    // reads as "there is nothing yet".
    let head_time = git_text(repo, &["log", "-1", "--format=%ct"]);
    let commit_count = git_text(repo, &["rev-list", "--count", "HEAD"]);

    // One line per branch. The content is irrelevant, we only count the lines.
    let branch_lines = git_text(repo, &["for-each-ref", "--format=x", "refs/heads"]);

    CommitHistory {
        last_commit: head_time.and_then(|time| time.parse().ok()),
        commits: commit_count.and_then(|count| count.parse().ok()).unwrap_or(0),
        branches: branch_lines.map_or(0, |lines| lines.lines().count() as u64),
    }
}

/// Returns git's output as trimmed text, or `None` if the command failed.
fn git_text(repo: &Path, args: &[&str]) -> Option<String> {
    let stdout = run_git(repo, args).ok()?;

    Some(String::from_utf8_lossy(&stdout).trim().to_owned())
}
