//! Finding repositories and collecting their statistics.

mod find_repos;
mod nested_repos;
mod repo_stats;
mod resolve_paths;
mod scan_repo;
mod scan_roots;

pub use find_repos::{Found, find_repos};
pub use repo_stats::RepoStats;
pub use resolve_paths::resolve_paths;
pub use scan_repo::scan_repo;
pub use scan_roots::{ScanFailure, ScanReport, scan_roots};
