use std::path::Path;

use super::run_git::run_git;

/// What the commit history says about a repository.
pub struct CommitHistory {
    /// Unix time of the HEAD commit, `None` for a repository without commits.
    pub last_commit: Option<i64>,
    pub commits: u64,
    pub branches: u64,
}

/// Reads the history facts. A repository without commits is valid, not an
/// error, so the commands that fail on an unborn HEAD fall back to "nothing".
pub fn commit_history(repo: &Path) -> CommitHistory {
    let text = |args: &[&str]| {
        run_git(repo, args)
            .ok()
            .map(|stdout| String::from_utf8_lossy(&stdout).trim().to_owned())
    };

    CommitHistory {
        last_commit: text(&["log", "-1", "--format=%ct"]).and_then(|time| time.parse().ok()),
        commits: text(&["rev-list", "--count", "HEAD"])
            .and_then(|count| count.parse().ok())
            .unwrap_or(0),
        branches: text(&["for-each-ref", "--format=x", "refs/heads"])
            .map_or(0, |refs| refs.lines().count() as u64),
    }
}
