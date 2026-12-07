//! What the window can ask for. Each command calls the core and passes the result
//! back; deciding things stays in the core.

mod cancel_job;
mod choose_root;
mod describe_error;
mod emit_progress;
mod notify;
mod open_dashboard;
mod overview;
mod perform_sweep;
mod pin_repo;
mod plan_sweep;
mod quit;
mod repo_detail;
mod restore;
mod roots;
mod run_sweep;
mod scan_and_plan;
mod scheduled_run;
mod session;
mod settings;
mod sweep_now;

// `generate_handler!` also needs the hidden items each `#[tauri::command]` creates
// next to its function, hence the `*`.
pub use cancel_job::*;
pub use choose_root::*;
pub use open_dashboard::*;
pub use overview::*;
pub use pin_repo::*;
pub use plan_sweep::*;
pub use quit::*;
pub use repo_detail::*;
pub use restore::*;
pub use roots::*;
pub use run_sweep::*;
pub use scheduled_run::scheduled_run;
pub use session::Session;
pub use settings::*;
pub use sweep_now::*;
