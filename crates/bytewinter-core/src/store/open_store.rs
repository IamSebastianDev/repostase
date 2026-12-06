use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use rusqlite::Connection;

/// The SQLite database behind the app.
pub struct Store {
    pub(super) connection: Connection,
}

/// Opens the database at `path`, creating the file, its folder and the schema
/// on first use.
pub fn open_store(path: &Path) -> Result<Store> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).with_context(|| format!("create {}", folder.display()))?;
    }

    let connection = Connection::open(path).with_context(|| format!("open {}", path.display()))?;
    connection.execute_batch(include_str!("schema.sql"))?;

    Ok(Store { connection })
}
