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
    /// Unix time of the newest file inside; a recent one means a build or an
    /// install may still be running.
    pub newest_mtime: Option<i64>,
}

/// Finds the regenerable directories of a repository.
///
/// A candidate has to pass three checks before it counts: it is on the
/// allowlist next to its marker, git ignores it, and it holds no tracked file.
/// Symlinks are never candidates, so nothing outside the repository is reached,
/// and `nested` repositories are skipped: they answer for their own artifacts,
/// with their own pins and their own recency.
pub fn find_artifacts(
    repo: &Path,
    tracked: &[PathBuf],
    nested: &[PathBuf],
    allowlist: &[Ecosystem],
) -> Result<Vec<Artifact>> {
    let mut artifacts: Vec<Artifact> = WalkDir::new(repo)
        .into_iter()
        // Candidates are yielded but not entered: their contents are the
        // artifact, and `node_modules` alone can hold thousands of folders.
        .filter_entry(|entry| {
            !is_git_dir(entry)
                && !nested.iter().any(|inner| inner == entry.path())
                && !inside_candidate(entry, allowlist)
        })
        .filter_map(Result::ok)
        .filter(|entry| entry.depth() > 0)
        .filter_map(|entry| {
            candidate(entry.path(), allowlist).map(|ecosystem| (entry.into_path(), ecosystem))
        })
        .filter_map(|(path, ecosystem)| confirm(repo, tracked, path, ecosystem).transpose())
        .collect::<Result<_>>()?;

    // Directory order differs between filesystems; reports must not.
    artifacts.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(artifacts)
}

fn is_git_dir(entry: &DirEntry) -> bool {
    entry.file_name() == ".git"
}

/// True for entries below a candidate. Depth 2 and up, so the repository root
/// itself is never mistaken for one.
fn inside_candidate(entry: &DirEntry, allowlist: &[Ecosystem]) -> bool {
    entry.depth() >= 2
        && entry
            .path()
            .parent()
            .is_some_and(|parent| candidate(parent, allowlist).is_some())
}

/// The ecosystem that lists `path` as a regenerable directory, if `path` is a
/// real directory (not a symlink) beside one of that ecosystem's markers.
fn candidate<'a>(path: &Path, allowlist: &'a [Ecosystem]) -> Option<&'a Ecosystem> {
    let name = path.file_name()?.to_str()?;
    let parent = path.parent()?;
    let is_real_dir = fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_dir());

    allowlist
        .iter()
        .filter(|ecosystem| ecosystem.directories.contains(&name))
        .find(|ecosystem| {
            is_real_dir
                && ecosystem
                    .markers
                    .iter()
                    .any(|marker| parent.join(marker).is_file())
        })
}

/// Applies the git checks and measures what survives.
fn confirm(
    repo: &Path,
    tracked: &[PathBuf],
    path: PathBuf,
    ecosystem: &Ecosystem,
) -> Result<Option<Artifact>> {
    let relative = path.strip_prefix(repo)?.to_path_buf();
    let holds_tracked_files = tracked.iter().any(|file| file.starts_with(&relative));

    if holds_tracked_files || !is_ignored(repo, &relative)? {
        return Ok(None);
    }

    let measure = measure_tree(&path, &[]);
    Ok(Some(Artifact {
        path: relative,
        ecosystem: ecosystem.name,
        bytes: measure.bytes,
        newest_mtime: measure.newest_mtime,
    }))
}
