//! What the window can ask for. Each command calls the core and passes the result
//! back; deciding things stays in the core.

mod add_root;
mod cancel_job;
mod confirm_delete;
mod describe_error;
mod edit_repo;
mod emit_progress;
mod notify;
mod open_dashboard;
mod open_privacy_settings;
mod overview;
mod perform_sweep;
mod pin_repo;
mod plan_sweep;
mod remove_root;
mod repo_detail;
mod restore;
mod reveal_repo;
mod review_delete;
mod roots;
mod run_sweep;
mod scan_and_plan;
mod scheduled_run;
mod session;
mod settings;
mod sweep_now;

// `generate_handler!` also needs the hidden items each `#[tauri::command]` creates
// next to its function, hence the `*`.
pub use add_root::*;
pub use cancel_job::*;
pub use confirm_delete::*;
pub use edit_repo::*;
pub use open_dashboard::*;
pub use open_privacy_settings::*;
pub use overview::*;
pub use pin_repo::*;
pub use plan_sweep::*;
pub use remove_root::*;
pub use repo_detail::*;
pub use restore::*;
pub use reveal_repo::*;
pub use review_delete::*;
pub use roots::*;
pub use run_sweep::*;
pub use scheduled_run::scheduled_run;
pub use session::Session;
pub use settings::*;
pub use sweep_now::*;
