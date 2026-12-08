//! Working with folders on disk.

mod locked_entry;
mod remove_tree;

pub use locked_entry::locked_entry;
pub use remove_tree::remove_tree;
