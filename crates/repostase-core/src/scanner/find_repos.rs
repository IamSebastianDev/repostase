use std::io;
use std::path::{Path, PathBuf};

use walkdir::{DirEntry, WalkDir};

// `.git` internals and build output hold no repositories worth reporting, and
// walking them would dominate the scan time.
/// Directory names the scanner never enters.
const SKIPPED: [&str; 5] = [".git", "node_modules", "target", "Library", ".Trash"];

// macOS keeps these on every volume and lets nobody read them. Entering them would
// report a permission problem the user can do nothing about.
const SYSTEM: [&str; 5] = [".Trashes", ".Spotlight-V100", ".fseventsd", ".DocumentRevisions-V100", ".TemporaryItems"];

/// What a search below a root turned up.
pub struct Found {
    /// The repositories, sorted by path.
    pub repos: Vec<PathBuf>,
    /// Folders the app was not allowed to read, sorted by path.
    pub unreadable: Vec<PathBuf>,
}

/// Finds every repository below `root`.
pub fn find_repos(root: &Path) -> io::Result<Found> {
    // A missing or locked root is an error and not an empty result, because it must
    // never look like "all your repositories are gone".
    if !root.is_dir() {
        let message = format!("scan root unavailable: {}", root.display());
        return Err(io::Error::new(io::ErrorKind::NotFound, message));
    }
    if let Err(error) = root.read_dir() {
        let message = format!("cannot read {}: check Full Disk Access in System Settings", root.display());
        return Err(io::Error::new(error.kind(), message));
    }

    // The walk continues inside a repository, because repositories nest. Symlinks
    // are not followed: they could lead outside the chosen root, or loop. A locked
    // folder is noted and passed over, so it cannot fail a scan.
    let walk = WalkDir::new(root).into_iter().filter_entry(|entry| !is_skipped(entry));

    let mut found = Found { repos: Vec::new(), unreadable: Vec::new() };
    for entry in walk {
        match entry {
            Ok(entry) if is_repo(&entry) => found.repos.push(entry.into_path()),
            Ok(_) => {}
            Err(error) => found.unreadable.extend(denied_path(&error)),
        }
    }

    // The filesystem guarantees no order, but reports should be stable.
    found.repos.sort();
    found.unreadable.sort();
    Ok(found)
}

/// Returns the path of an error that is about permissions.
fn denied_path(error: &walkdir::Error) -> Option<PathBuf> {
    let denied = error.io_error()?.kind() == io::ErrorKind::PermissionDenied;

    error.path().filter(|_| denied).map(Path::to_path_buf)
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
    if entry.depth() == 0 {
        return false;
    }
    let Some(name) = entry.file_name().to_str() else {
        return false;
    };

    SKIPPED.contains(&name) || SYSTEM.contains(&name)
}
