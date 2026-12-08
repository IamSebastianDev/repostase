use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use serde::Serialize;

/// How far a long job has come.
#[derive(Clone, Serialize)]
pub struct Progress<'a> {
    pub done: usize,
    pub total: usize,
    /// The repository just finished.
    pub path: &'a Path,
}

// The app has to show progress and offer a cancel button, while tests and simple
// commands care about neither. `Sync` lets parallel workers share the callback.
/// Lets the caller follow a long job and stop it.
pub struct Job<'a> {
    /// Set to stop the job.
    pub cancel: &'a AtomicBool,
    pub on_progress: &'a (dyn Fn(Progress) + Sync),
}

static NEVER_CANCELLED: AtomicBool = AtomicBool::new(false);

fn ignore_progress(_: Progress) {}

impl Job<'static> {
    /// A job nobody watches or cancels.
    pub fn unattended() -> Self {
        Job { cancel: &NEVER_CANCELLED, on_progress: &ignore_progress }
    }
}

impl Job<'_> {
    /// Returns whether the caller asked to stop.
    pub fn is_cancelled(&self) -> bool {
        self.cancel.load(Ordering::SeqCst)
    }
}
