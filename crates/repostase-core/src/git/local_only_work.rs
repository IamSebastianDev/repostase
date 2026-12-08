use std::path::Path;

use anyhow::Result;
use serde::Serialize;

use super::is_repository_root::is_repository_root;
use super::run_git::run_git;

/// Work in a repository that no remote can give back.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LocalWork {
    /// Modified, staged or untracked files.
    Uncommitted,
    Stash,
    Unpushed,
    /// Git cannot tell what the repository holds.
    Unreadable,
}

/// Returns the first kind of local-only work found in a repository, if any.
pub fn local_only_work(repo: &Path) -> Option<LocalWork> {
    // The answer decides whether something gets deleted, so a git command that
    // fails counts as work to keep.
    inspect(repo).unwrap_or(Some(LocalWork::Unreadable))
}

/// Asks git about each kind of local-only work.
fn inspect(repo: &Path) -> Result<Option<LocalWork>> {
    // For a leftover `.git`, git would answer with the parent repository.
    if !is_repository_root(repo)? {
        return Ok(Some(LocalWork::Unreadable));
    }

    if has_uncommitted_files(repo)? {
        return Ok(Some(LocalWork::Uncommitted));
    }

    if !run_git(repo, &["stash", "list"])?.is_empty() {
        return Ok(Some(LocalWork::Stash));
    }

    Ok(has_unpushed_commits(repo)?.then_some(LocalWork::Unpushed))
}

/// Returns whether the working tree differs from the last commit.
fn has_uncommitted_files(repo: &Path) -> Result<bool> {
    // The last two flags override user settings that would hide changes. The file
    // system monitor is off because it is a program named by the repository's own
    // config, and this repository arrived inside build output.
    const ARGS: [&str; 6] =
        ["-c", "core.fsmonitor=false", "status", "--porcelain", "--untracked-files=normal", "--ignore-submodules=none"];

    Ok(!run_git(repo, &ARGS)?.is_empty())
}

/// Returns whether there are commits that no remote has seen.
fn has_unpushed_commits(repo: &Path) -> Result<bool> {
    if has_commits(repo, &["--branches", "--not", "--remotes"])? {
        return Ok(true);
    }

    // A detached HEAD is on no branch, so it needs its own look. A tag counts as
    // published here, because package managers check dependencies out that way.
    // `symbolic-ref` fails exactly when HEAD is detached.
    let is_detached = run_git(repo, &["symbolic-ref", "--quiet", "HEAD"]).is_err();

    Ok(is_detached && has_commits(repo, &["HEAD", "--not", "--remotes", "--tags"])?)
}

/// Returns whether the revision selection contains any commit.
fn has_commits(repo: &Path, selection: &[&str]) -> Result<bool> {
    let args = [&["rev-list", "--max-count=1"], selection].concat();

    Ok(!run_git(repo, &args)?.is_empty())
}
