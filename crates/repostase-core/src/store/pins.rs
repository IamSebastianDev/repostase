use std::collections::HashSet;
use std::path::{Path, PathBuf};

use anyhow::Result;
use rusqlite::params;

use super::open_store::Store;

/// Pins a repository, or lets go of it again.
pub fn set_pinned(store: &Store, repo: &Path, pinned: bool) -> Result<()> {
    let sql = match pinned {
        true => "INSERT OR IGNORE INTO pins (path) VALUES (?1)",
        false => "DELETE FROM pins WHERE path = ?1",
    };
    store.connection.execute(sql, params![repo.display().to_string()])?;

    Ok(())
}

/// Returns the pinned repositories.
pub fn pinned_repos(store: &Store) -> Result<HashSet<PathBuf>> {
    let mut statement = store.connection.prepare("SELECT path FROM pins")?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0).map(PathBuf::from))?;
    let repos = rows.collect::<rusqlite::Result<_>>()?;

    Ok(repos)
}
