use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use rusqlite::Connection;

// The connection is only visible inside the `store` module (`pub(super)`), so all
// SQL lives here and nothing else has to know the table layout.
/// The SQLite database behind the app.
pub struct Store {
    pub(super) connection: Connection,
}

/// Opens the database at `path`, creating file, folder and schema if needed.
pub fn open_store(path: &Path) -> Result<Store> {
    // Setting everything up on first use leaves no separate step to forget.
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).with_context(|| format!("create {}", folder.display()))?;
    }
    let connection = Connection::open(path).with_context(|| format!("open {}", path.display()))?;

    // `include_str!` copies the SQL file into the program at compile time, so the
    // schema stays readable as SQL with nothing extra to ship. Every statement is
    // `IF NOT EXISTS`, which makes running it on each start harmless.
    connection.execute_batch(include_str!("schema.sql"))?;

    Ok(Store { connection })
}
