use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use anyhow::Result;
use serde::Serialize;
use walkdir::WalkDir;

use crate::git::{LocalWork, local_only_work, run_git};
use crate::scanner::scan_repo;
use crate::sweep::Ecosystem;

/// Something that would be gone for good with the repository.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum Loss {
    /// Modified, staged or untracked files.
    Uncommitted {
        files: u64,
    },
    /// Commits no remote has seen.
    Unpushed {
        commits: u64,
    },
    Stashes {
        count: u64,
    },
    /// The history exists only here.
    NoRemote,
    /// Ignored files that a build would not bring back, such as `.env`.
    Ignored {
        paths: Vec<PathBuf>,
    },
    /// A repository inside with work of its own.
    Repository {
        path: PathBuf,
        work: LocalWork,
    },
    /// A worktree elsewhere that depends on this repository.
    Worktree {
        path: PathBuf,
    },
    /// Git cannot tell what the repository holds.
    Unreadable,
}

/// Returns what deleting `repo` would lose.
pub fn find_losses(repo: &Path, allowlist: &[Ecosystem]) -> Vec<Loss> {
    // "Nothing to lose" must never mean "could not look", so a failure is reported
    // as a loss of its own.
    let mut losses = inspect(repo, allowlist).unwrap_or_else(|_| vec![Loss::Unreadable]);
    losses.extend(nested_work(repo));

    losses
}

/// Asks git about the repository itself.
fn inspect(repo: &Path, allowlist: &[Ecosystem]) -> Result<Vec<Loss>> {
    let mut losses = Vec::new();
    losses.extend(uncommitted(repo)?);
    losses.extend(ignored(repo, allowlist)?);

    // For a linked worktree or a submodule `.git` is a file: the history lives in
    // another repository and survives.
    if !repo.join(".git").is_dir() {
        return Ok(losses);
    }

    losses.extend(history(repo)?);
    losses.extend(stashes(repo)?);
    losses.extend(worktrees(repo)?);

    Ok(losses)
}

/// Counts the changes that are not committed.
fn uncommitted(repo: &Path) -> Result<Option<Loss>> {
    // The file system monitor is a program named by the repository's own config.
    const ARGS: [&str; 5] = ["-c", "core.fsmonitor=false", "status", "--porcelain", "--untracked-files=all"];
    let files = count_lines(&run_git(repo, &ARGS)?);

    Ok((files > 0).then_some(Loss::Uncommitted { files }))
}

/// Lists the ignored files that are not build output.
fn ignored(repo: &Path, allowlist: &[Ecosystem]) -> Result<Option<Loss>> {
    // `--directory` names an ignored folder once instead of every file in it.
    const ARGS: [&str; 6] = ["ls-files", "--others", "--ignored", "--exclude-standard", "--directory", "-z"];
    let stdout = run_git(repo, &ARGS)?;
    let artifacts = scan_repo(repo, allowlist)?.artifacts;

    let names = stdout.split(|&byte| byte == 0).filter(|name| !name.is_empty());
    let paths = names.map(|name| PathBuf::from(OsStr::from_bytes(name)));
    // Build output can be rebuilt, and Finder writes `.DS_Store` by itself.
    let is_rebuilt = |path: &PathBuf| artifacts.iter().any(|artifact| path.starts_with(&artifact.path));
    let is_noise = |path: &PathBuf| path.file_name() == Some(OsStr::new(".DS_Store"));
    let paths: Vec<PathBuf> = paths.filter(|path| !is_rebuilt(path) && !is_noise(path)).collect();

    Ok((!paths.is_empty()).then_some(Loss::Ignored { paths }))
}

/// Finds commits that only this repository holds.
fn history(repo: &Path) -> Result<Option<Loss>> {
    // A repository without any commit has no history to lose.
    if count(repo, &["--all"])? == 0 {
        return Ok(None);
    }
    if run_git(repo, &["remote"])?.is_empty() {
        return Ok(Some(Loss::NoRemote));
    }

    // A detached `HEAD` is on no branch, and a tag can be all that holds a commit.
    let commits = count(repo, &["HEAD", "--branches", "--tags", "--not", "--remotes"])?;

    Ok((commits > 0).then_some(Loss::Unpushed { commits }))
}

/// Counts the commits of a revision selection.
fn count(repo: &Path, selection: &[&str]) -> Result<u64> {
    let args = [&["rev-list", "--count"], selection].concat();
    let stdout = run_git(repo, &args)?;

    Ok(String::from_utf8_lossy(&stdout).trim().parse()?)
}

/// Counts the stashes.
fn stashes(repo: &Path) -> Result<Option<Loss>> {
    let count = count_lines(&run_git(repo, &["stash", "list"])?);

    Ok((count > 0).then_some(Loss::Stashes { count }))
}

/// Lists the worktrees that live outside the repository.
fn worktrees(repo: &Path) -> Result<Vec<Loss>> {
    let stdout = run_git(repo, &["worktree", "list", "--porcelain"])?;
    let lines = stdout.split(|&byte| byte == b'\n');
    let paths = lines.filter_map(|line| line.strip_prefix(b"worktree "));
    let paths = paths.map(|path| PathBuf::from(OsStr::from_bytes(path)));

    // Git lists the repository itself too, and may know it by its resolved path.
    let root = repo.canonicalize()?;
    let outside = paths.filter(|path| !path.canonicalize().is_ok_and(|resolved| resolved.starts_with(&root)));

    Ok(outside.map(|path| Loss::Worktree { path }).collect())
}

/// Finds the repositories inside that hold work of their own.
fn nested_work(repo: &Path) -> Vec<Loss> {
    // Every folder is searched, build output included: all of it is deleted.
    let entries = WalkDir::new(repo).min_depth(2).sort_by_file_name().into_iter().filter_map(Result::ok);
    let git_entries = entries.filter(|entry| entry.file_name() == ".git");
    let nested = git_entries.filter_map(|entry| entry.path().parent().map(Path::to_path_buf));

    let with_work = nested.filter_map(|path| {
        let work = local_only_work(&path)?;
        let path = path.strip_prefix(repo).ok()?.to_path_buf();

        Some(Loss::Repository { path, work })
    });

    with_work.collect()
}

fn count_lines(output: &[u8]) -> u64 {
    output.split(|&byte| byte == b'\n').filter(|line| !line.is_empty()).count() as u64
}
