use anyhow::Result;

use crate::store::{Store, latest_scan, load_roots, load_settings};

const HOUR: i64 = 60 * 60;

/// Returns the unix time of the next scheduled run, `None` while there is none.
pub fn next_run(store: &Store) -> Result<Option<i64>> {
    let settings = load_settings(store)?;
    if settings.paused {
        return Ok(None);
    }

    // The schedule starts with the first scan the user asks for: the app never
    // walks a folder on its own before that. Any later scan restarts the clock.
    let roots = load_roots(store)?;
    let last = latest_scan(store, &roots)?;

    Ok(last.map(|scan| scan.scanned_at + settings.scan_every_hours * HOUR))
}
