//! What the window can ask for. Each command calls the core and passes the result
//! back; deciding things stays in the core.

mod cancel_job;
mod choose_root;
mod describe_error;
mod emit_progress;
mod overview;
mod plan_sweep;
mod restore;
mod roots;
mod run_sweep;
mod session;

// `generate_handler!` also needs the hidden items each `#[tauri::command]` creates
// next to its function, hence the `*`.
pub use cancel_job::*;
pub use choose_root::*;
pub use overview::*;
pub use plan_sweep::*;
pub use restore::*;
pub use roots::*;
pub use run_sweep::*;
pub use session::Session;
