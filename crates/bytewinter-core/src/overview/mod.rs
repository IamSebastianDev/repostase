//! What the dashboard shows, read from the latest snapshot.

mod load_overview;
mod refresh_overview;

pub use load_overview::{Overview, OverviewRepo, load_overview};
pub use refresh_overview::refresh_overview;
