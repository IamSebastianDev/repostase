use std::path::PathBuf;

use anyhow::Result;
use clap::Args;
use repostase_core::job::Job;
use repostase_core::store::default_store_path;
use repostase_core::sweep::{PrepareRequest, PreparedSweep, prepare_sweep};

/// Arguments shared by `plan` and `sweep`.
#[derive(Args)]
pub struct PlanArgs {
    #[arg(required = true)]
    pub roots: Vec<PathBuf>,
    /// A repository is stale after this many days without activity. Defaults to
    /// the app's setting, or 90.
    #[arg(long)]
    pub stale_days: Option<i64>,
    /// Database file; defaults to the app's Application Support folder.
    #[arg(long)]
    pub db: Option<PathBuf>,
}

/// Plans a sweep as the arguments ask, and returns the database it was planned with.
pub fn prepare_plan(args: PlanArgs) -> Result<(PathBuf, PreparedSweep)> {
    let store_path = args.db.map_or_else(default_store_path, Ok)?;
    let job = Job::unattended();
    let request =
        PrepareRequest { roots: &args.roots, store_path: &store_path, stale_after_days: args.stale_days, job: &job };
    let prepared = prepare_sweep(&request)?;

    Ok((store_path, prepared))
}
