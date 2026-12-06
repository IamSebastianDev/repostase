const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];

/// Decimal units with one decimal ("41.8 GB"), like the mockups and like the
/// size Finder reports.
pub fn format_bytes(bytes: u64) -> String {
    let exponent = (bytes.max(1).ilog10() / 3).min(UNITS.len() as u32 - 1) as usize;

    match exponent {
        0 => format!("{bytes} B"),
        _ => format!(
            "{:.1} {}",
            bytes as f64 / 1000f64.powi(exponent as i32),
            UNITS[exponent]
        ),
    }
}
