use std::path::Path;

use anyhow::{Result, bail};

use super::prepare_sweep::{PrepareRequest, PreparedSweep, prepare_sweep};
use crate::scanner::resolve_paths;

/// Plans a sweep of a single repository inside the roots of the request.
pub fn prepare_repo_sweep(request: &PrepareRequest, repo: &Path) -> Result<PreparedSweep> {
    let roots = resolve_paths(request.roots)?;
    let repo = resolve_paths(&[repo.to_path_buf()])?.remove(0);
    if !roots.iter().any(|root| repo.starts_with(root)) {
        bail!("{} is not in a chosen folder", repo.display());
    }

    // Only this repository is scanned. Repositories nested in it turn up too and
    // are dropped again, as the user asked for this one.
    let scanned = [repo.clone()];
    let narrowed = PrepareRequest { roots: &scanned, ..*request };
    let mut prepared = prepare_sweep(&narrowed)?;
    prepared.plan.items.retain(|item| item.path == repo);
    prepared.plan.skipped.retain(|skipped| skipped.path == repo);
    prepared.plan.kept.retain(|kept| kept.repo == repo);

    // The sweep still has to protect the chosen folders, not the repository.
    prepared.roots = roots;
    Ok(prepared)
}
