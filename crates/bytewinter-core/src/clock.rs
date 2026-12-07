use std::time::{SystemTime, UNIX_EPOCH};

/// Returns the current time in seconds since the Unix epoch.
pub fn unix_now() -> i64 {
    // The core handles time as plain unix seconds: it is what git and the
    // filesystem hand us, and it goes into SQLite unchanged. Logic that depends on
    // "now" takes it as an argument, so only the edges read the clock and tests
    // stay deterministic.
    let since_epoch = SystemTime::now().duration_since(UNIX_EPOCH);

    // This only fails on a clock set before 1970. Zero makes every repository look
    // freshly used, so nothing would be swept on a broken clock.
    since_epoch.map_or(0, |elapsed| elapsed.as_secs() as i64)
}
