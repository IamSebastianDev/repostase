//! Persistence in SQLite.

mod default_store_path;
mod forget_repo;
mod latest_scan;
mod manifests;
mod open_store;
mod pins;
mod repo_detail;
mod roots;
mod save_rescan;
mod save_scan;
mod scan_history;
mod settings;
mod sweep_history;
mod sweep_log;

pub use default_store_path::default_store_path;
pub use forget_repo::forget_repo;
pub use latest_scan::{StoredLanguage, StoredRepo, StoredScan, latest_scan};
pub use manifests::{
    Manifest, ManifestArtifact, mark_restored, pending_manifest, restore_times, save_manifest, swept_repos,
};
pub use open_store::{Store, open_store};
pub use pins::{pinned_repos, set_pinned};
pub use repo_detail::{DetailArtifact, DetailLanguage, RepoDetail, repo_detail};
pub use roots::{load_roots, save_roots};
pub use save_rescan::save_rescan;
pub use save_scan::save_scan;
pub use scan_history::{ScanSummary, scan_history};
pub use settings::{Settings, SweepMode, load_settings, save_settings};
pub use sweep_history::{SweepTotal, SweptFolder, sweep_history};
pub use sweep_log::{LogEntry, begin_sweep, log_removal, sweep_log};
