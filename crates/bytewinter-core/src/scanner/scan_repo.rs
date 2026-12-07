use std::path::{Path, PathBuf};

use anyhow::Result;

use super::nested_repos::nested_repos;
use super::repo_stats::RepoStats;
use crate::code::count_code;
use crate::git::{commit_history, tracked_files, working_state};
use crate::size::{SizeBreakdown, TreeMeasure, measure_tree};
use crate::sweep::{ALLOWLIST, Artifact, find_artifacts};

/// Collects the statistics of a single repository.
pub fn scan_repo(repo: &Path) -> Result<RepoStats> {
    // Repositories inside this one (submodules, or a workspace of checkouts) are
    // scanned in their own right. Counting them here too would report their disk
    // usage twice, and worse, would let this repository sweep their build output
    // without regard to their own pins or recent work. So they are found first and
    // every step below leaves them out.
    let nested = nested_repos(repo)?;
    let tracked = own_tracked_files(repo, &nested)?;

    let artifacts = find_artifacts(repo, &tracked, &nested, &ALLOWLIST)?;
    let history = commit_history(repo);
    let state = working_state(repo)?;
    let languages = count_code(repo, &relative_paths(repo, &nested));

    // The tracked files give us two things in one pass: how much disk the source
    // takes, and when a file was last edited.
    let source = measure_files(repo, &tracked);
    let sizes = measure_sizes(repo, source.bytes, &nested, &artifacts);

    // "Last activity" is the later of the last commit and the last edit. Someone
    // who has been working for a week without committing is clearly still active.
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
    })
}

/// Tracked files that belong to this repository itself. Git lists a submodule as a
/// single tracked entry, which we drop because the submodule counts on its own.
fn own_tracked_files(repo: &Path, nested: &[PathBuf]) -> Result<Vec<PathBuf>> {
    let mut tracked = tracked_files(repo)?;
    tracked.retain(|file| !nested.contains(&repo.join(file)));

    Ok(tracked)
}

/// Paths relative to the repository, the form tokei expects for exclusions.
///
/// The `'a` says the returned strings borrow from `paths`: we hand out views into
/// the existing paths instead of copying them.
fn relative_paths<'a>(repo: &Path, paths: &'a [PathBuf]) -> Vec<&'a str> {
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
    let git_dir = repo.join(".git");

    // The artifacts are the bulk of the disk and were already measured when they
    // were found, so they are pruned here to avoid walking them a second time.
    let mut pruned = nested.to_vec();
    pruned.push(git_dir.clone());
    pruned.extend(artifacts.iter().map(|artifact| repo.join(&artifact.path)));

    let working_tree = measure_tree(repo, &pruned).bytes;

    SizeBreakdown {
        git: measure_tree(&git_dir, &[]).bytes,
        source,
        // "Other" is what remains of the working tree once the source is taken out.
        // `saturating_sub` stops at zero instead of wrapping around, should a file
        // change size between the two walks.
        other: working_tree.saturating_sub(source),
        regenerable: artifacts.iter().map(|artifact| artifact.bytes).sum(),
    }
}
