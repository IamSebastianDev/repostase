use std::env;
use std::path::PathBuf;

use anyhow::{Context, Result};

/// Returns `~/Library/Application Support/Bytewinter/bytewinter.db`.
pub fn default_store_path() -> Result<PathBuf> {
    // This is where macOS apps keep their data. CLI and app share it, so a scan
    // from the terminal shows up in the dashboard.
    let home = env::var_os("HOME").context("HOME is not set")?;

    Ok(PathBuf::from(home).join("Library/Application Support/Bytewinter/bytewinter.db"))
}
