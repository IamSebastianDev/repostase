use anyhow::Result;
use bytewinter_core::size::format_bytes;
use bytewinter_core::store::{SweepMode, default_store_path, load_settings, open_store};
use tauri::{AppHandle, Emitter, Manager};

use super::notify::notify;
use super::perform_sweep::perform_sweep;
use super::scan_and_plan::scan_and_plan;
use super::session::Session;

/// Scans, then does what the settings ask: announce, or sweep.
pub fn scheduled_run(app: &AppHandle) -> Result<()> {
    let session = app.state::<Session>();
    let _job = session.start_job()?;
    let mode = load_settings(&open_store(&default_store_path()?)?)?.mode;
    let prepared = scan_and_plan(app, &session, None)?;

    // Nothing to say is said by keeping quiet.
    let ready = prepared.plan.reclaimable_bytes();
    let message = match mode {
        SweepMode::Review => (ready > 0).then(|| format!("{} ready to reclaim", format_bytes(ready))),
        SweepMode::Automatic => {
            let freed = perform_sweep(app, &session, &prepared)?.freed_bytes();
            (freed > 0).then(|| format!("Freed {}", format_bytes(freed)))
        }
    };
    if let Some(message) = message {
        notify(app, &message);
    }

    let _ = app.emit("overview-changed", ());
    Ok(())
}
