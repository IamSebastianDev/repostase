use std::path::Path;

use anyhow::Result;

use super::allowlist::allowlist;
use super::plan_sweep::PlanConfig;
use crate::store::{Store, load_settings, open_store, pinned_repos, restore_times};

// The app and the CLI both go through here, so a pin set in one holds in the other.
/// Returns the settings of a sweep as the user has them.
pub fn load_plan_config(store: &Store) -> Result<PlanConfig> {
    let settings = load_settings(store)?;
    let stale_after_days = settings.stale_after_days;
    let allowlist = allowlist(&settings.rules);
    let pinned = pinned_repos(store)?;
    let restored_at = restore_times(store)?;

    Ok(PlanConfig { stale_after_days, pinned, restored_at, allowlist, ..PlanConfig::default() })
}

/// Like `load_plan_config`, with the defaults while there is no database.
pub fn stored_plan_config(store_path: &Path) -> Result<PlanConfig> {
    // A dry run should not create files, and without a database nothing has ever
    // been pinned, changed or restored.
    if !store_path.exists() {
        return Ok(PlanConfig::default());
    }

    load_plan_config(&open_store(store_path)?)
}
