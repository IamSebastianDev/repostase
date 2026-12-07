use std::time::{SystemTime, UNIX_EPOCH};

/// Seconds since the Unix epoch.
///
/// Everything time-related in the core is a plain number of unix seconds. That is
/// what git and the filesystem hand us anyway, it goes into SQLite unchanged, and
/// comparing two of them needs no date library.
///
/// Logic that depends on "now" takes it as an argument instead of calling this.
/// Only the edges (the CLI, later the app) read the clock, so a test can put a
/// repository exactly 200 days in the past and get the same answer every run.
pub fn unix_now() -> i64 {
    let since_epoch = SystemTime::now().duration_since(UNIX_EPOCH);

    // The only way this fails is a system clock set before 1970. Zero makes every
    // repository look freshly used, so nothing would be swept on a broken clock.
    since_epoch.map_or(0, |elapsed| elapsed.as_secs() as i64)
}
