use anyhow::Result;

use super::next_run::next_run;
use crate::store::Store;

// A run that failed leaves no new scan, so it stays due. This keeps a missing
// volume from being tried every minute.
const RETRY_AFTER: i64 = 60 * 60;

/// Returns whether a scheduled run should start now.
pub fn is_due(store: &Store, last_attempt: Option<i64>, now: i64) -> Result<bool> {
    let Some(next) = next_run(store)? else {
        return Ok(false);
    };
    let rested = last_attempt.is_none_or(|attempt| now - attempt >= RETRY_AFTER);

    Ok(now >= next && rested)
}
