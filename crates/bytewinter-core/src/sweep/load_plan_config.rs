use anyhow::Result;

use super::plan_sweep::PlanConfig;
use crate::store::{Store, load_settings, pinned_repos, restore_times};

// The app and the CLI both go through here, so a pin set in one holds in the other.
/// Returns the settings of a sweep as the user has them.
pub fn load_plan_config(store: &Store) -> Result<PlanConfig> {
    let stale_after_days = load_settings(store)?.stale_after_days;
    let pinned = pinned_repos(store)?;
    let restored_at = restore_times(store)?;

    Ok(PlanConfig { stale_after_days, pinned, restored_at, ..PlanConfig::default() })
}
