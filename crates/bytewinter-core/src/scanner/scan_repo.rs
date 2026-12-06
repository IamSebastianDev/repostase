use std::path::Path;

use anyhow::Result;

use super::nested_repos::nested_repos;
use super::repo_stats::RepoStats;
use crate::code::count_code;
use crate::git::{commit_history, tracked_files, working_state};
use crate::size::{SizeBreakdown, measure_tree};
use crate::sweep::{ALLOWLIST, find_artifacts};

/// Collects the statistics of a single repository.
pub fn scan_repo(repo: &Path) -> Result<RepoStats> {
    // Repositories inside this one (submodules, or a workspace of checkouts)
    // are scanned in their own right. Counting them here too would report
    // their disk usage twice and let this repository sweep their artifacts.
    let nested = nested_repos(repo)?;
    let nested_relative: Vec<_> = nested
        .iter()
        .filter_map(|inner| inner.strip_prefix(repo).ok()?.to_str())
        .collect();

    let tracked: Vec<_> = tracked_files(repo)?
        .into_iter()
        .filter(|file| !nested.contains(&repo.join(file)))
        .collect();
    let artifacts = find_artifacts(repo, &tracked, &nested, &ALLOWLIST)?;
    let history = commit_history(repo);
    let state = working_state(repo)?;
    let languages = count_code(repo, &nested_relative);

    // Source is measured file by file, so its newest mtime can feed the last
    // activity at the same time.
    let source = tracked
        .iter()
        .map(|file| measure_tree(&repo.join(file), &[]))
        .fold((0, None), |(bytes, newest), measure| {
            (bytes + measure.bytes, newest.max(measure.newest_mtime))
        });

    // The working tree is walked once, with `.git` and the artifacts pruned:
    // artifacts are the bulk of the disk and were already measured.
    let git_dir = repo.join(".git");
    let pruned: Vec<_> = std::iter::once(git_dir.clone())
        .chain(nested.iter().cloned())
        .chain(artifacts.iter().map(|artifact| repo.join(&artifact.path)))
        .collect();
    let working_tree = measure_tree(repo, &pruned).bytes;

    let sizes = SizeBreakdown {
        git: measure_tree(&git_dir, &[]).bytes,
        source: source.0,
        other: working_tree.saturating_sub(source.0),
        regenerable: artifacts.iter().map(|artifact| artifact.bytes).sum(),
    };

    Ok(RepoStats {
        path: repo.to_path_buf(),
        last_commit: history.last_commit,
        last_activity: history.last_commit.max(source.1),
        commits: history.commits,
        branches: history.branches,
        uncommitted_files: state.uncommitted_files,
        unpushed: state.unpushed,
        sizes,
        files: languages.iter().map(|language| language.files).sum(),
        languages,
        artifacts,
    })
}
