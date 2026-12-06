use std::io;
use std::path::{Path, PathBuf};

use walkdir::{DirEntry, WalkDir};

/// Directories the scanner never enters. `.git` internals and build output
/// hold no repositories worth reporting, and walking them dominates scan time.
const SKIPPED: [&str; 5] = [".git", "node_modules", "target", "Library", ".Trash"];

/// Finds every repository below `root`, sorted by path.
///
/// A repository is a directory containing `.git`, as a directory or as a file,
/// so linked worktrees and submodules are detected too. Symlinks are never
/// followed. A root that is not a directory is an error rather than an empty
/// result: an unmounted volume must never look like "no repositories left".
pub fn find_repos(root: &Path) -> io::Result<Vec<PathBuf>> {
    if !root.is_dir() {
        let message = format!("scan root unavailable: {}", root.display());
        return Err(io::Error::new(io::ErrorKind::NotFound, message));
    }

    // Unreadable entries are skipped; one locked folder should not fail a scan.
    let mut repos: Vec<PathBuf> = WalkDir::new(root)
        .into_iter()
        .filter_entry(|entry| !is_skipped(entry))
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_dir() && entry.path().join(".git").exists())
        .map(DirEntry::into_path)
        .collect();

    repos.sort();
    Ok(repos)
}

fn is_skipped(entry: &DirEntry) -> bool {
    // The root is always entered, whatever it is called.
    entry.depth() > 0
        && entry
            .file_name()
            .to_str()
            .is_some_and(|name| SKIPPED.contains(&name))
}
