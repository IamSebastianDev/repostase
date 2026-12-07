use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use rusqlite::Connection;

/// The SQLite database behind the app.
///
/// The connection is only visible inside the `store` module (`pub(super)`), so all
/// SQL lives here and the rest of the code never has to know the table layout.
pub struct Store {
    pub(super) connection: Connection,
}

/// Opens the database at `path`, creating the file, its folder and the schema on
/// first use. There is no separate setup step for the user to forget.
pub fn open_store(path: &Path) -> Result<Store> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).with_context(|| format!("create {}", folder.display()))?;
    }

    let connection = Connection::open(path).with_context(|| format!("open {}", path.display()))?;

    // `include_str!` copies the SQL file into the program at compile time. The
    // schema stays readable as SQL, with nothing extra to ship. Every statement is
    // `IF NOT EXISTS`, so running it on each start is harmless.
    connection.execute_batch(include_str!("schema.sql"))?;

    Ok(Store { connection })
}
