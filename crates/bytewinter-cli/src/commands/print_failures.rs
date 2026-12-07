use bytewinter_core::scanner::ScanFailure;

/// Lists the repositories that could not be scanned.
///
/// They go to stderr, so piping the report into another tool stays clean while the
/// person at the terminal still sees that something is missing from it.
pub fn print_failures(failures: &[ScanFailure]) {
    for failure in failures {
        eprintln!("skipped {}: {}", failure.path.display(), failure.error);
    }
}
