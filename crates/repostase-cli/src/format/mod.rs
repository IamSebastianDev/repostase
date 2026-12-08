//! Text rendering for the terminal.

mod format_age;

// The app's notifications word sizes the same way, so this one lives in the core.
pub use format_age::format_age;
pub use repostase_core::size::format_bytes;
