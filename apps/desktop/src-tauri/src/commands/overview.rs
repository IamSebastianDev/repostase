use anyhow::Result;
use bytewinter_core::clock::unix_now;
use bytewinter_core::overview::{Overview, load_overview};
use bytewinter_core::store::{default_store_path, open_store};

use super::describe_error::describe_error;

/// Returns what the dashboard shows, `null` before the first scan.
#[tauri::command(async)]
pub fn overview() -> Result<Option<Overview>, String> {
    latest().map_err(describe_error)
}

fn latest() -> Result<Option<Overview>> {
    load_overview(&open_store(&default_store_path()?)?, unix_now())
}
