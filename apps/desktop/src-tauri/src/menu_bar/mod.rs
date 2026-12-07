//! Living in the menu bar: the icon, its popover and how the windows come and go.

mod build_tray;
mod handle_run_event;
mod handle_window_event;
mod show_dashboard;
mod toggle_popover;

pub use build_tray::build_tray;
pub use handle_run_event::handle_run_event;
pub use handle_window_event::handle_window_event;
pub use show_dashboard::show_dashboard;
