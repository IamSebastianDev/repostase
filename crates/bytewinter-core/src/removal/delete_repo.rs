use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

use super::preview_removal::{RemovalPreview, preview_removal};
use crate::store::{LogEntry, Store, begin_sweep, forget_repo, log_removal};

// Finder and indexers can drop a file into a folder while it is being emptied.
const ATTEMPTS: u32 = 3;

/// Deletes the repository of a confirmed preview, permanently.
pub fn delete_repo(store: &mut Store, preview: &RemovalPreview, now: i64) -> Result<()> {
    let repo = &preview.path;

    // The preview may be minutes old. Everything is looked at again, and work that
    // appeared since is never deleted unseen.
    let current = preview_removal(store, repo)?;
    if let Some(reason) = current.blocked {
        bail!("Nothing was deleted. {reason}");
    }
    if current.losses != preview.losses {
        bail!("Nothing was deleted: the repository has changed. Try again.");
    }

    remove(repo).with_context(|| format!("{} may be partly deleted", repo.display()))?;

    // An empty path in the log stands for the whole repository.
    let sweep_id = begin_sweep(store, now)?;
    let entry = LogEntry { repo: repo.clone(), path: PathBuf::new(), bytes: current.bytes, removed_at: now };
    log_removal(store, sweep_id, &entry)?;

    forget_repo(store, repo, now)
}

/// Removes the folder, trying again if something was added while it ran.
fn remove(repo: &Path) -> io::Result<()> {
    // `remove_dir_all` removes symlinks it meets without following them.
    for _ in 1..ATTEMPTS {
        match fs::remove_dir_all(repo) {
            Err(error) if error.kind() == ErrorKind::DirectoryNotEmpty => continue,
            result => return result,
        }
    }

    fs::remove_dir_all(repo)
}
