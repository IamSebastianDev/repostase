use bytewinter_core::scanner::ScanFailure;

/// Prints the repositories that could not be scanned to stderr.
pub fn print_failures(failures: &[ScanFailure]) {
    // On stderr, piping the report into another tool stays clean while the person
    // at the terminal still sees that something is missing from it.
    for failure in failures {
        eprintln!("skipped {}: {}", failure.path.display(), failure.error);
    }
}
