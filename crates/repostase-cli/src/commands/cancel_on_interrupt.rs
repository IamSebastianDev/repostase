use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::Result;

/// Returns a flag that Ctrl-C sets, in place of ending the process.
pub fn cancel_on_interrupt() -> Result<Arc<AtomicBool>> {
    // The long jobs stop at a point of their own choosing: a sweep between two
    // repositories, a rebuild by ending its process group.
    let cancel = Arc::new(AtomicBool::new(false));
    let on_interrupt = Arc::clone(&cancel);
    ctrlc::set_handler(move || on_interrupt.store(true, Ordering::SeqCst))?;

    Ok(cancel)
}
