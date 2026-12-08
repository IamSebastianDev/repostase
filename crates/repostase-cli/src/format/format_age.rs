const DAY: i64 = 24 * 60 * 60;

/// Formats a point in time as "today" or "N days ago".
pub fn format_age(unix_time: Option<i64>, now: i64) -> String {
    // Days are the finest step we show, since staleness is measured in them.
    let Some(time) = unix_time else {
        return "never".into();
    };

    // A file can carry a timestamp in the future (clock drift, unpacked archives).
    // `max(0)` shows that as "today" instead of a negative age.
    match (now - time).max(0) / DAY {
        0 => "today".into(),
        1 => "1 day ago".into(),
        days => format!("{days} days ago"),
    }
}
