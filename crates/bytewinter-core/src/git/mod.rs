//! Facts read from the `git` binary.

mod commit_history;
mod is_ignored;
mod run_git;
mod tracked_files;
mod working_state;

pub use commit_history::{CommitHistory, commit_history};
pub use is_ignored::is_ignored;
pub use run_git::run_git;
pub use tracked_files::tracked_files;
pub use working_state::{WorkingState, working_state};
