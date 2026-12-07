//! Persistence in SQLite.

mod default_store_path;
mod latest_scan;
mod manifests;
mod open_store;
mod roots;
mod save_rescan;
mod save_scan;
mod scan_history;
mod sweep_log;

pub use default_store_path::default_store_path;
pub use latest_scan::{StoredLanguage, StoredRepo, StoredScan, latest_scan};
pub use manifests::{
    Manifest, ManifestArtifact, mark_restored, pending_manifest, restore_times, save_manifest, swept_repos,
};
pub use open_store::{Store, open_store};
pub use roots::{load_roots, save_roots};
pub use save_rescan::save_rescan;
pub use save_scan::save_scan;
pub use scan_history::{ScanSummary, scan_history};
pub use sweep_log::{LogEntry, begin_sweep, log_removal, reclaimed_bytes, sweep_log};
