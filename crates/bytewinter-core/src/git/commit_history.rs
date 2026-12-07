use std::path::Path;

use super::run_git::run_git;

/// What the commit history says about a repository.
pub struct CommitHistory {
    /// Unix time of the HEAD commit, `None` for a repository without commits.
    pub last_commit: Option<i64>,
    pub commits: u64,
    pub branches: u64,
}

/// Reads the history facts.
///
/// This deliberately cannot fail. A repository right after `git init` has no HEAD
/// commit, and git reports that as an error. For us it is a perfectly valid state,
/// so every failure here reads as "there is nothing yet".
pub fn commit_history(repo: &Path) -> CommitHistory {
    let head_time = git_text(repo, &["log", "-1", "--format=%ct"]);
    let commit_count = git_text(repo, &["rev-list", "--count", "HEAD"]);
    // One line per local branch. The line content is irrelevant, we only count.
    let branch_lines = git_text(repo, &["for-each-ref", "--format=x", "refs/heads"]);

    CommitHistory {
        last_commit: head_time.and_then(|time| time.parse().ok()),
        commits: commit_count.and_then(|count| count.parse().ok()).unwrap_or(0),
        branches: branch_lines.map_or(0, |lines| lines.lines().count() as u64),
    }
}

/// Git output as trimmed text, or `None` if the command failed.
fn git_text(repo: &Path, args: &[&str]) -> Option<String> {
    let stdout = run_git(repo, args).ok()?;

    Some(String::from_utf8_lossy(&stdout).trim().to_owned())
}
