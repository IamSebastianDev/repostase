use std::io;
use std::path::{Path, PathBuf};

use walkdir::{DirEntry, WalkDir};

/// Directories the scanner never enters. `.git` internals and build output hold
/// no repositories worth reporting, and walking them would dominate the scan time.
const SKIPPED: [&str; 5] = [".git", "node_modules", "target", "Library", ".Trash"];

/// Finds every repository below `root`, sorted by path.
///
/// The walk continues inside a repository once found, because repositories nest:
/// submodules, or a whole drive that is itself under git.
///
/// Symlinks are never followed. They could lead outside the root the user chose,
/// or loop back into it.
pub fn find_repos(root: &Path) -> io::Result<Vec<PathBuf>> {
    // A missing root is an error and not an empty result. An unmounted volume must
    // never look like "all your repositories are gone".
    if !root.is_dir() {
        let message = format!("scan root unavailable: {}", root.display());
        return Err(io::Error::new(io::ErrorKind::NotFound, message));
    }

    // `filter_entry` prunes: a skipped directory is not descended into at all.
    let walk = WalkDir::new(root).into_iter().filter_entry(|entry| !is_skipped(entry));

    // Unreadable entries are dropped silently. One locked folder somewhere on a
    // drive should not fail the whole scan.
    let readable = walk.filter_map(Result::ok);
    let mut repos: Vec<PathBuf> = readable.filter(is_repo).map(DirEntry::into_path).collect();

    // The filesystem returns entries in no guaranteed order; reports should be
    // stable from one scan to the next.
    repos.sort();
    Ok(repos)
}

/// A repository is a directory containing `.git`. We check for existence only, not
/// for a directory, because linked worktrees and submodules use a `.git` file.
fn is_repo(entry: &DirEntry) -> bool {
    entry.file_type().is_dir() && entry.path().join(".git").exists()
}

fn is_skipped(entry: &DirEntry) -> bool {
    // The root itself is always entered, whatever it is called. Someone may well
    // keep their repositories in a folder named `target`.
    let is_root = entry.depth() == 0;
    let name = entry.file_name().to_str();

    !is_root && name.is_some_and(|name| SKIPPED.contains(&name))
}
