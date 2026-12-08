use std::path::PathBuf;

use anyhow::Result;
use rusqlite::params;

use super::open_store::Store;

/// Replaces the folders that are scanned for repositories.
pub fn save_roots(store: &Store, roots: &[PathBuf]) -> Result<()> {
    store.connection.execute("DELETE FROM roots", [])?;

    for root in roots {
        let path = root.display().to_string();
        store.connection.execute("INSERT OR IGNORE INTO roots (path) VALUES (?1)", params![path])?;
    }

    Ok(())
}

/// Returns the folders that are scanned for repositories.
pub fn load_roots(store: &Store) -> Result<Vec<PathBuf>> {
    let mut statement = store.connection.prepare("SELECT path FROM roots ORDER BY path")?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0).map(PathBuf::from))?;
    let roots = rows.collect::<rusqlite::Result<_>>()?;

    Ok(roots)
}
