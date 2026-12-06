use std::time::{SystemTime, UNIX_EPOCH};

/// Seconds since the Unix epoch. Everything time-related in the core is plain
/// unix seconds, and anything that needs "now" takes it as an argument, so the
/// logic stays deterministic and only the edges read the clock.
pub fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs() as i64)
}
