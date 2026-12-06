use std::env;
use std::path::PathBuf;

use anyhow::{Context, Result};

/// `~/Library/Application Support/Bytewinter/bytewinter.db`, where macOS apps
/// keep their data.
pub fn default_store_path() -> Result<PathBuf> {
    let home = env::var_os("HOME").context("HOME is not set")?;

    Ok(PathBuf::from(home).join("Library/Application Support/Bytewinter/bytewinter.db"))
}
