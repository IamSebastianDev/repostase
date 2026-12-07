use anyhow::Result;
use rusqlite::Row;
use serde::Serialize;

use super::open_store::Store;

/// What one sweep freed.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SweepTotal {
    pub swept_at: i64,
    pub bytes: u64,
}

/// Returns every sweep that removed something, oldest first.
pub fn sweep_history(store: &Store) -> Result<Vec<SweepTotal>> {
    // The join leaves out sweeps that were cancelled before removing anything.
    let sql = "SELECT sweeps.swept_at, SUM(sweep_items.bytes)
        FROM sweeps JOIN sweep_items ON sweep_items.sweep_id = sweeps.id
        GROUP BY sweeps.id ORDER BY sweeps.swept_at, sweeps.id";

    let mut statement = store.connection.prepare(sql)?;
    let to_total = |row: &Row| Ok(SweepTotal { swept_at: row.get(0)?, bytes: row.get::<_, i64>(1)? as u64 });
    let rows = statement.query_map([], to_total)?;
    let totals = rows.collect::<rusqlite::Result<_>>()?;

    Ok(totals)
}
