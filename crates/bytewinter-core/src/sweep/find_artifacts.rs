use std::fs;
use std::path::{Path, PathBuf};

use anyhow::Result;
use walkdir::{DirEntry, WalkDir};

use super::ecosystem::Ecosystem;
use crate::git::is_ignored;
use crate::size::measure_tree;

/// A regenerable directory inside a repository.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Artifact {
    /// Relative to the repository root.
    pub path: PathBuf,
    pub ecosystem: &'static str,
    pub bytes: u64,
    /// Unix time of the newest file inside.
    pub newest_mtime: Option<i64>,
}

/// Finds the regenerable directories of a repository, sorted by path.
pub fn find_artifacts(
    repo: &Path,
    tracked: &[PathBuf],
    nested: &[PathBuf],
    allowlist: &[Ecosystem],
) -> Result<Vec<Artifact>> {
    // This is the most safety-critical step: only what it returns can ever be
    // deleted. A directory has to pass every check:
    //
    // 1. It is on the allowlist and sits next to its marker file.
    // 2. It is a real directory, not a symlink, so nothing outside is reached.
    // 3. It holds no tracked file.
    // 4. Git ignores it.
    //
    // The cheap checks come first, so git is only asked about real candidates. We
    // walk the whole repository, because monorepos keep build output in many
    // subfolders.
    let walk = WalkDir::new(repo).into_iter().filter_entry(|entry| should_enter(entry, nested, allowlist));

    let mut artifacts = Vec::new();
    for entry in walk.filter_map(Result::ok) {
        // Depth 0 is the repository itself, which is never an artifact.
        if entry.depth() == 0 {
            continue;
        }

        let Some(ecosystem) = candidate(entry.path(), allowlist) else {
            continue;
        };
        let Some(artifact) = confirm(repo, tracked, entry.path(), ecosystem)? else {
            continue;
        };

        artifacts.push(artifact);
    }

    // Directory order differs between filesystems; reports must not.
    artifacts.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(artifacts)
}

/// Decides whether the walk may visit an entry.
fn should_enter(entry: &DirEntry, nested: &[PathBuf], allowlist: &[Ecosystem]) -> bool {
    // Nested repositories answer for their own build output. A candidate is visited
    // but not entered: its contents are the artifact, and `node_modules` alone can
    // hold thousands of folders.
    let is_git_dir = entry.file_name() == ".git";
    let is_nested_repo = nested.iter().any(|inner| inner == entry.path());

    !is_git_dir && !is_nested_repo && !is_inside_candidate(entry, allowlist)
}

/// Returns whether the entry is a direct child of a candidate.
fn is_inside_candidate(entry: &DirEntry, allowlist: &[Ecosystem]) -> bool {
    // Starting at depth 2 means the repository root can never be taken for a
    // candidate and prune everything.
    if entry.depth() < 2 {
        return false;
    }

    let parent = entry.path().parent();
    parent.is_some_and(|parent| candidate(parent, allowlist).is_some())
}

/// Returns the ecosystem that claims `path` as its build output, if any.
fn candidate<'a>(path: &Path, allowlist: &'a [Ecosystem]) -> Option<&'a Ecosystem> {
    // The `'a` says the returned ecosystem is borrowed from `allowlist`.
    let name = path.file_name()?.to_str()?;
    let parent = path.parent()?;

    // Comparing names first keeps the walk fast: most entries match nothing and
    // never cost us a look at the disk.
    let ecosystem = allowlist.iter().find(|entry| entry.directories.contains(&name) && has_marker(entry, parent))?;

    is_real_directory(path).then_some(ecosystem)
}

/// Returns whether `folder` contains one of the ecosystem's marker files.
fn has_marker(ecosystem: &Ecosystem, folder: &Path) -> bool {
    ecosystem.markers.iter().any(|marker| folder.join(marker).is_file())
}

/// Returns whether `path` is a directory and not a symlink to one.
fn is_real_directory(path: &Path) -> bool {
    // `symlink_metadata` describes the link itself rather than what it points to.
    fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_dir())
}

/// Applies the git checks to a candidate and measures it if it passes.
fn confirm(repo: &Path, tracked: &[PathBuf], path: &Path, ecosystem: &Ecosystem) -> Result<Option<Artifact>> {
    // Someone may have committed a file into an ignored folder with `git add -f`.
    // `Ok(None)` means "not ours to delete", an error means we could not tell.
    let relative = path.strip_prefix(repo)?.to_path_buf();
    let holds_tracked_files = tracked.iter().any(|file| file.starts_with(&relative));
    if holds_tracked_files || !is_ignored(repo, &relative)? {
        return Ok(None);
    }

    // Only confirmed artifacts are measured, since that means walking all of them.
    let measure = measure_tree(path, &[]);
    Ok(Some(Artifact {
        path: relative,
        ecosystem: ecosystem.name,
        bytes: measure.bytes,
        newest_mtime: measure.newest_mtime,
    }))
}
