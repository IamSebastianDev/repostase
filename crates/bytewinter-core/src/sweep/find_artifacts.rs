use std::fs;
use std::path::{Path, PathBuf};

use anyhow::Result;
use serde::Serialize;
use walkdir::{DirEntry, WalkDir};

use super::ecosystem::Ecosystem;
use crate::disk::locked_entry;
use crate::git::{LocalWork, is_ignored, local_only_work};
use crate::size::measure_tree;

/// A regenerable directory inside a repository.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Artifact {
    /// Relative to the repository root.
    pub path: PathBuf,
    pub ecosystem: String,
    pub bytes: u64,
    /// Unix time of the newest file inside.
    pub newest_mtime: Option<i64>,
}

/// Why a build output directory stays.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
// `tag` writes the variant's name into a `kind` field, which the UI branches on.
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum KeptReason {
    /// A repository inside holds work that exists only there.
    LocalWork {
        /// Relative to the repository root.
        repository: PathBuf,
        work: LocalWork,
    },
    /// Something inside may not be deleted.
    NoPermission {
        /// Absolute, since it can be the folder around the output.
        path: PathBuf,
    },
}

/// A build output directory that stays.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct KeptArtifact {
    /// Relative to the repository root.
    pub path: PathBuf,
    pub bytes: u64,
    pub reason: KeptReason,
}

/// The build output of a repository.
#[derive(Default)]
pub struct Findings {
    pub removable: Vec<Artifact>,
    pub kept: Vec<KeptArtifact>,
}

/// The verdict on one candidate.
enum Finding {
    Removable(Artifact),
    Kept(KeptArtifact),
}

/// Finds the regenerable directories of a repository, sorted by path.
pub fn find_artifacts(
    repo: &Path,
    tracked: &[PathBuf],
    nested: &[PathBuf],
    allowlist: &[Ecosystem],
) -> Result<Findings> {
    // This is the most safety-critical step: only what it calls removable can
    // ever be deleted. A directory has to pass every check:
    //
    // 1. It is on the allowlist and sits next to its marker file.
    // 2. It is a real directory, not a symlink, so nothing outside is reached.
    // 3. It holds no tracked file.
    // 4. Git ignores it.
    // 5. No repository inside it holds work that exists only there.
    // 6. All of it may be deleted.
    //
    // The cheap checks come first, so git is only asked about real candidates. We
    // walk the whole repository, because monorepos keep build output in many
    // subfolders.
    let walk = WalkDir::new(repo).into_iter().filter_entry(|entry| should_enter(entry, nested, allowlist));

    let mut findings = Findings::default();
    for entry in walk.filter_map(Result::ok) {
        // Depth 0 is the repository itself, which is never an artifact.
        if entry.depth() == 0 {
            continue;
        }

        let Some(ecosystem) = candidate(entry.path(), allowlist) else {
            continue;
        };
        match confirm(repo, tracked, entry.path(), ecosystem)? {
            Some(Finding::Removable(artifact)) => findings.removable.push(artifact),
            Some(Finding::Kept(kept)) => findings.kept.push(kept),
            None => {}
        }
    }

    // Directory order differs between filesystems; reports must not.
    findings.removable.sort_by(|a, b| a.path.cmp(&b.path));
    findings.kept.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(findings)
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
    let claims = |entry: &&Ecosystem| lists(entry, name) && has_marker(entry, parent);
    let ecosystem = allowlist.iter().find(claims)?;

    is_real_directory(path).then_some(ecosystem)
}

/// Returns whether the ecosystem removes folders of this name.
fn lists(ecosystem: &Ecosystem, name: &str) -> bool {
    ecosystem.directories.iter().any(|directory| directory == name)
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
fn confirm(repo: &Path, tracked: &[PathBuf], path: &Path, ecosystem: &Ecosystem) -> Result<Option<Finding>> {
    // Someone may have committed a file into an ignored folder with `git add -f`.
    // `Ok(None)` means "not ours to delete", an error means we could not tell.
    let relative = path.strip_prefix(repo)?.to_path_buf();
    let holds_tracked_files = tracked.iter().any(|file| file.starts_with(&relative));
    if holds_tracked_files || !is_ignored(repo, &relative)? {
        return Ok(None);
    }

    // Only confirmed artifacts are measured, since that means walking all of them.
    let measure = measure_tree(path, &[]);
    let bytes = measure.bytes;

    if let Some(reason) = reason_to_keep(repo, path, &measure.repositories)? {
        return Ok(Some(Finding::Kept(KeptArtifact { path: relative, bytes, reason })));
    }

    let newest_mtime = measure.newest_mtime;
    let artifact = Artifact { path: relative, ecosystem: ecosystem.name.clone(), bytes, newest_mtime };
    Ok(Some(Finding::Removable(artifact)))
}

/// Returns why a confirmed artifact still has to stay, if it does.
fn reason_to_keep(repo: &Path, path: &Path, repositories: &[PathBuf]) -> Result<Option<KeptReason>> {
    // A clone inside build output can be cloned again, unless someone worked in it:
    // a dependency patched in `node_modules/`, an editable install in `.venv/`.
    if let Some((repository, work)) = first_local_work(repositories) {
        let repository = repository.strip_prefix(repo)?.to_path_buf();
        return Ok(Some(KeptReason::LocalWork { repository, work }));
    }

    // Left over from `sudo` or a container, say. Starting on it would remove part of
    // the folder and then fail.
    Ok(locked_entry(path).map(|path| KeptReason::NoPermission { path }))
}

/// Returns the first repository with local-only work, and what it is.
fn first_local_work(repositories: &[PathBuf]) -> Option<(&PathBuf, LocalWork)> {
    repositories.iter().find_map(|repository| Some((repository, local_only_work(repository)?)))
}
