use std::path::PathBuf;

use anyhow::{Context, Result, bail};

use super::preview_removal::{RemovalPreview, preview_removal};
use crate::disk::remove_tree;
use crate::store::{LogEntry, Store, begin_sweep, forget_repo, log_removal};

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

    remove_tree(repo).with_context(|| format!("{} may be partly deleted", repo.display()))?;

    // An empty path in the log stands for the whole repository.
    let sweep_id = begin_sweep(store, now)?;
    let entry = LogEntry { repo: repo.clone(), path: PathBuf::new(), bytes: current.bytes, removed_at: now };
    log_removal(store, sweep_id, &entry)?;

    forget_repo(store, repo, now)
}
