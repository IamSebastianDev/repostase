use std::path::PathBuf;

use anyhow::Result;

use crate::scanner::scan_repo;
use crate::store::{Store, save_rescan};
use crate::sweep::load_plan_config;

// A sweep or a restore changes a few repositories. Scanning only those keeps the
// dashboard right without walking the whole drive again.
/// Rescans the `changed` repositories and stores the result.
pub fn refresh_overview(store: &mut Store, roots: &[PathBuf], changed: &[PathBuf], now: i64) -> Result<()> {
    let allowlist = load_plan_config(store)?.allowlist;

    // A repository that cannot be scanned right now keeps its previous numbers.
    let rescanned: Vec<_> = changed.iter().filter_map(|repo| scan_repo(repo, &allowlist).ok()).collect();

    save_rescan(store, roots, &rescanned, now)
}
