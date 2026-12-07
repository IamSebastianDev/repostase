use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};

use anyhow::{Result, anyhow};
use bytewinter_core::removal::RemovalPreview;
use bytewinter_core::sweep::PreparedSweep;

/// What the app remembers between two commands.
#[derive(Default)]
pub struct Session {
    // The plan shown in the window is kept here. The window only names repositories
    // out of it, so it can never ask for a path that was not planned.
    /// The sweep waiting to be confirmed.
    pub reviewed: Mutex<Option<PreparedSweep>>,
    /// The repository waiting to be deleted.
    pub removal: Mutex<Option<RemovalPreview>>,
    /// Set to stop the running job.
    pub cancel: AtomicBool,
    running: Mutex<()>,
}

impl Session {
    /// Claims the one job slot, until the returned guard is dropped.
    pub fn start_job(&self) -> Result<MutexGuard<'_, ()>> {
        // Two windows can ask for work. Scanning, sweeping and rebuilding at once
        // would get in each other's way, and share one cancel switch.
        let guard = self.running.try_lock().map_err(|_| anyhow!("another task is running"))?;
        self.cancel.store(false, Ordering::SeqCst);

        Ok(guard)
    }
}
