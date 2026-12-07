use std::sync::Mutex;
use std::sync::atomic::AtomicBool;

use bytewinter_core::sweep::PreparedSweep;

/// What the app remembers between two commands.
#[derive(Default)]
pub struct Session {
    // The plan shown in the window is kept here. The window only names repositories
    // out of it, so it can never ask for a path that was not planned.
    /// The sweep waiting to be confirmed.
    pub reviewed: Mutex<Option<PreparedSweep>>,
    /// Set to stop the running job.
    pub cancel: AtomicBool,
}
