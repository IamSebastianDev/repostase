const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];

/// Formats a byte count in decimal units, such as "41.8 GB".
pub fn format_bytes(bytes: u64) -> String {
    // Decimal (1 GB = 1000 MB) is what Finder shows, so the numbers can be compared.
    // The number of digits gives the unit: every three digits is one step up.
    // `max(1)` avoids taking the logarithm of zero.
    let steps = bytes.max(1).ilog10() / 3;
    let unit = (steps as usize).min(UNITS.len() - 1);

    // Plain bytes are whole numbers, so no decimal there.
    if unit == 0 {
        return format!("{bytes} B");
    }

    let value = bytes as f64 / 1000f64.powi(unit as i32);
    format!("{value:.1} {}", UNITS[unit])
}
