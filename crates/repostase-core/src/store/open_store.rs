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
    add_missing_columns(&connection)?;

    Ok(Store { connection })
}

// `IF NOT EXISTS` leaves an existing table as it was, so columns added since a
// database was created have to be added to it here.
const ADDED_COLUMNS: [(&str, &str, &str); 3] = [
    ("repo_languages", "comments", "INTEGER"),
    ("repo_languages", "blanks", "INTEGER"),
    ("scans", "unreadable", "TEXT"),
];

fn add_missing_columns(connection: &Connection) -> Result<()> {
    for (table, column, kind) in ADDED_COLUMNS {
        let sql = "SELECT COUNT(*) FROM pragma_table_info(?1) WHERE name = ?2";
        let found: i64 = connection.query_row(sql, [table, column], |row| row.get(0))?;

        if found == 0 {
            connection.execute(&format!("ALTER TABLE {table} ADD COLUMN {column} {kind}"), [])?;
        }
    }

    Ok(())
}
