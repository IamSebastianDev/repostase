use std::collections::HashMap;
use std::path::{Path, PathBuf};

use anyhow::Result;
use bytewinter_core::clock::unix_now;
use bytewinter_core::job::Job;
use bytewinter_core::scanner::{ScanReport, scan_roots};
use bytewinter_core::store::{default_store_path, open_store, restore_times};
use bytewinter_core::sweep::{Plan, PlanConfig, plan_sweep};
use clap::Args;

use super::resolve_paths::resolve_paths;

/// Arguments shared by `plan` and `sweep`.
#[derive(Args)]
pub struct PlanArgs {
    #[arg(required = true)]
    pub roots: Vec<PathBuf>,
    /// A repository is stale after this many days without activity.
    #[arg(long, default_value_t = 90)]
    pub stale_days: i64,
    /// Database file; defaults to the app's Application Support folder.
    #[arg(long)]
    pub db: Option<PathBuf>,
}

/// A freshly computed plan and what it was computed from.
pub struct PreparedPlan {
    pub roots: Vec<PathBuf>,
    pub store_path: PathBuf,
    pub report: ScanReport,
    pub config: PlanConfig,
    pub plan: Plan,
    pub now: i64,
}

/// Scans the roots and plans a sweep.
pub fn prepare_plan(args: PlanArgs) -> Result<PreparedPlan> {
    // We scan fresh instead of reading the last snapshot: a plan decides what may be
    // deleted, so it has to be based on what is on disk now, not yesterday.
    let roots = resolve_paths(&args.roots)?;
    let store_path = args.db.map_or_else(default_store_path, Ok)?;
    let now = unix_now();
    let report = scan_roots(&roots, &Job::unattended())?;

    let restored_at = previous_restores(&store_path)?;
    let config = PlanConfig { stale_after_days: args.stale_days, restored_at, ..PlanConfig::default() };
    let plan = plan_sweep(&report.repos, &config, now);

    Ok(PreparedPlan { roots, store_path, report, config, plan, now })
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
