use std::collections::HashMap;
use std::path::{Path, PathBuf};

use anyhow::Result;

use super::plan_sweep::{Plan, PlanConfig, plan_sweep};
use crate::clock::unix_now;
use crate::job::Job;
use crate::scanner::{ScanReport, resolve_paths, scan_roots};
use crate::store::{open_store, restore_times};

/// What to plan a sweep from.
#[derive(Clone, Copy)]
pub struct PrepareRequest<'a> {
    pub roots: &'a [PathBuf],
    pub store_path: &'a Path,
    pub stale_after_days: i64,
    pub job: &'a Job<'a>,
}

// A review and the sweep that follows it have to agree on all of this, so it
// travels together.
/// A freshly computed plan and what it was computed from.
pub struct PreparedSweep {
    pub roots: Vec<PathBuf>,
    pub report: ScanReport,
    pub config: PlanConfig,
    pub plan: Plan,
    pub now: i64,
}

/// Scans the roots and plans a sweep. Deletes and writes nothing.
pub fn prepare_sweep(request: &PrepareRequest) -> Result<PreparedSweep> {
    // We scan fresh instead of reading the last snapshot: a plan decides what may be
    // deleted, so it has to be based on what is on disk now, not yesterday.
    let roots = resolve_paths(request.roots)?;
    let now = unix_now();
    let report = scan_roots(&roots, request.job)?;

    let restored_at = previous_restores(request.store_path)?;
    let config = PlanConfig { stale_after_days: request.stale_after_days, restored_at, ..PlanConfig::default() };
    let plan = plan_sweep(&report.repos, &config, now);

    Ok(PreparedSweep { roots, report, config, plan, now })
}

/// Reads when repositories were restored, if there is a database yet.
fn previous_restores(store_path: &Path) -> Result<HashMap<PathBuf, i64>> {
    // A dry run should not create files, and without a database nothing has ever
    // been restored.
    if !store_path.exists() {
        return Ok(HashMap::new());
    }

    restore_times(&open_store(store_path)?)
}
