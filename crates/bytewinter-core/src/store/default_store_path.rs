use std::env;
use std::path::PathBuf;

use anyhow::{Context, Result};

/// `~/Library/Application Support/Bytewinter/bytewinter.db`, where macOS apps are
/// expected to keep their data. The CLI and the app share it, so a scan from the
/// terminal shows up in the dashboard.
pub fn default_store_path() -> Result<PathBuf> {
    let home = env::var_os("HOME").context("HOME is not set")?;

    Ok(PathBuf::from(home).join("Library/Application Support/Bytewinter/bytewinter.db"))
}
