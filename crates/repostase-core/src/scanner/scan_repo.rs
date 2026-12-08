use std::path::{Path, PathBuf};

use anyhow::{Result, bail};

use super::nested_repos::nested_repos;
use super::repo_stats::RepoStats;
use crate::code::count_code;
use crate::git::{commit_history, is_repository_root, tracked_files, working_state};
use crate::size::{SizeBreakdown, TreeMeasure, measure_tree};
use crate::sweep::{Artifact, Ecosystem, Findings, find_artifacts};

/// Collects the statistics of a single repository.
pub fn scan_repo(repo: &Path, allowlist: &[Ecosystem]) -> Result<RepoStats> {
    // Everything below asks git about this folder, so first make sure git agrees
    // that this folder is the repository.
    if !is_repository_root(repo)? {
        bail!("git resolves {} to a different repository", repo.display());
    }

    // Repositories inside this one are scanned on their own. Counting them here too
    // would report their disk usage twice, and would let this repository sweep
    // their build output regardless of their pins or recent work. So we find them
    // first and every step below leaves them out.
    let nested = nested_repos(repo)?;
    let tracked = own_tracked_files(repo, &nested)?;

    // Gather the independent facts.
    let Findings { removable: artifacts, kept } = find_artifacts(repo, &tracked, &nested, allowlist)?;
    let history = commit_history(repo);
    let state = working_state(repo)?;
    let languages = count_code(repo, &relative_paths(repo, &nested));

    // The tracked files give us two things in one pass: how much disk the source
    // takes, and when a file was last edited.
    let source = measure_files(repo, &tracked);
    let sizes = measure_sizes(repo, source.bytes, &nested, &artifacts);

    // Activity is the later of the last commit and the last edit, because someone
    // working for a week without committing is clearly still active.
    let last_activity = history.last_commit.max(source.newest_mtime);
    let files = languages.iter().map(|language| language.files).sum();

    Ok(RepoStats {
        path: repo.to_path_buf(),
        last_commit: history.last_commit,
        last_activity,
        commits: history.commits,
        branches: history.branches,
        uncommitted_files: state.uncommitted_files,
        unpushed: state.unpushed,
        sizes,
        files,
        languages,
        artifacts,
        kept,
    })
}

/// Lists the tracked files that belong to this repository itself.
fn own_tracked_files(repo: &Path, nested: &[PathBuf]) -> Result<Vec<PathBuf>> {
    // Git lists a submodule as a single tracked entry. It counts on its own.
    let mut tracked = tracked_files(repo)?;
    tracked.retain(|file| !nested.contains(&repo.join(file)));

    Ok(tracked)
}

/// Returns the paths relative to the repository.
fn relative_paths<'a>(repo: &Path, paths: &'a [PathBuf]) -> Vec<&'a str> {
    // This is the form tokei expects for exclusions. The `'a` says the strings
    // borrow from `paths` instead of being copies.
    paths.iter().filter_map(|path| path.strip_prefix(repo).ok()?.to_str()).collect()
}

/// Adds up the measurements of individual files.
fn measure_files(repo: &Path, files: &[PathBuf]) -> TreeMeasure {
    let mut total = TreeMeasure::default();

    for file in files {
        let measure = measure_tree(&repo.join(file), &[]);
        total.bytes += measure.bytes;
        total.newest_mtime = total.newest_mtime.max(measure.newest_mtime);
    }

    total
}

/// Splits the disk usage into history, source, other and regenerable.
fn measure_sizes(repo: &Path, source: u64, nested: &[PathBuf], artifacts: &[Artifact]) -> SizeBreakdown {
    // The artifacts are the bulk of the disk and were measured when they were
    // found, so we prune them here to avoid walking them twice.
    let git_dir = repo.join(".git");
    let mut pruned = nested.to_vec();
    pruned.push(git_dir.clone());
    pruned.extend(artifacts.iter().map(|artifact| repo.join(&artifact.path)));
    let working_tree = measure_tree(repo, &pruned).bytes;

    // "Other" is what remains of the working tree without the source.
    // `saturating_sub` stops at zero should a file change size between the walks.
    SizeBreakdown {
        git: measure_tree(&git_dir, &[]).bytes,
        source,
        other: working_tree.saturating_sub(source),
        regenerable: artifacts.iter().map(|artifact| artifact.bytes).sum(),
    }
}
