use std::io;
use std::path::{Path, PathBuf};

use walkdir::{DirEntry, WalkDir};

// `.git` internals and build output hold no repositories worth reporting, and
// walking them would dominate the scan time.
/// Directory names the scanner never enters.
const SKIPPED: [&str; 5] = [".git", "node_modules", "target", "Library", ".Trash"];

/// Finds every repository below `root`, sorted by path.
pub fn find_repos(root: &Path) -> io::Result<Vec<PathBuf>> {
    // A missing root is an error and not an empty result, because an unmounted
    // volume must never look like "all your repositories are gone".
    if !root.is_dir() {
        let message = format!("scan root unavailable: {}", root.display());
        return Err(io::Error::new(io::ErrorKind::NotFound, message));
    }

    // The walk continues inside a repository, because repositories nest. Symlinks
    // are not followed: they could lead outside the chosen root, or loop. Skipped
    // and unreadable folders are dropped, so one locked folder cannot fail a scan.
    let walk = WalkDir::new(root).into_iter().filter_entry(|entry| !is_skipped(entry));
    let readable = walk.filter_map(Result::ok);
    let mut repos: Vec<PathBuf> = readable.filter(is_repo).map(DirEntry::into_path).collect();

    // The filesystem guarantees no order, but reports should be stable.
    repos.sort();
    Ok(repos)
}

/// Returns whether the entry is a directory containing `.git`.
fn is_repo(entry: &DirEntry) -> bool {
    // `.git` only has to exist: linked worktrees and submodules use a file.
    entry.file_type().is_dir() && entry.path().join(".git").exists()
}

/// Returns whether the walk should leave this entry out.
fn is_skipped(entry: &DirEntry) -> bool {
    // The root is always entered, whatever its name. Someone may well keep their
    // repositories in a folder called `target`.
    let is_root = entry.depth() == 0;
    let name = entry.file_name().to_str();

    !is_root && name.is_some_and(|name| SKIPPED.contains(&name))
}
