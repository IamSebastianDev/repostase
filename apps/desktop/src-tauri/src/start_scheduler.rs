use std::thread;
use std::time::Duration;

use anyhow::Result;
use bytewinter_core::clock::unix_now;
use bytewinter_core::schedule::is_due;
use bytewinter_core::store::{default_store_path, open_store};
use tauri::AppHandle;

use crate::commands::scheduled_run;

// Looking at the clock once a minute also copes with a Mac that slept through the
// due time: the first look after waking finds the run overdue.
const TICK: Duration = Duration::from_secs(60);

/// Starts the background thread that carries out scheduled runs.
pub fn start_scheduler(app: AppHandle) {
    thread::spawn(move || {
        let mut last_attempt = None;
        loop {
            thread::sleep(TICK);

            let now = unix_now();
            if !due(last_attempt, now).unwrap_or(false) {
                continue;
            }
            last_attempt = Some(now);

            // Nobody is watching, so a failure is only recorded. The run is tried
            // again later.
            if let Err(error) = scheduled_run(&app) {
                eprintln!("bytewinter: scheduled run failed: {error:#}");
            }
        }
    });
}

fn due(last_attempt: Option<i64>, now: i64) -> Result<bool> {
    is_due(&open_store(&default_store_path()?)?, last_attempt, now)
}
