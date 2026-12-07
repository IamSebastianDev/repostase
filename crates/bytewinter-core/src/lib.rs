//! Bytewinter's core: everything the CLI and the desktop shell share.
//!
//! The core is a library so each domain can be exercised without a GUI.
//! Domains live in their own modules, one concern per file.

pub mod clock;
pub mod code;
pub mod disk;
pub mod git;
pub mod job;
pub mod overview;
pub mod rebuild;
pub mod removal;
pub mod scanner;
pub mod schedule;
pub mod size;
pub mod store;
pub mod sweep;
