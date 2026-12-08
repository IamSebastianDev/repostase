//! Deleting a whole repository, by hand.
//!
//! A sweep only removes what can be rebuilt. This removes everything, so it is
//! kept apart: it is never scheduled, and it says first what exists nowhere else.

mod delete_repo;
mod find_losses;
mod preview_removal;
mod removal_blocker;

pub use delete_repo::delete_repo;
pub use find_losses::{Loss, find_losses};
pub use preview_removal::{RemovalPreview, preview_removal};
