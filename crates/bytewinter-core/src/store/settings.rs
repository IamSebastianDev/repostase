use anyhow::{Result, bail};
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};

use super::open_store::Store;
use crate::sweep::Rules;

/// What a scheduled run does with what it finds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SweepMode {
    /// Say what could be freed and wait.
    #[default]
    Review,
    /// Sweep without asking.
    Automatic,
}

// `default` fills in whatever an older version of the app did not store yet.
/// What the user chose.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// Days without activity after which a repository is stale.
    pub stale_after_days: i64,
    /// Hours between two scheduled runs.
    pub scan_every_hours: i64,
    pub mode: SweepMode,
    pub paused: bool,
    /// Changes to what counts as build output.
    pub rules: Rules,
    /// Application that opens repositories; empty picks an installed one.
    pub editor: String,
    /// Name of the colour theme.
    pub theme: String,
}

impl Default for Settings {
    fn default() -> Self {
        // The defaults from the spec: daily, and review first.
        Self {
            stale_after_days: 90,
            scan_every_hours: 24,
            mode: SweepMode::Review,
            paused: false,
            rules: Rules::default(),
            editor: String::new(),
            theme: "frost".to_owned(),
        }
    }
}

/// Returns the stored settings, or the defaults.
pub fn load_settings(store: &Store) -> Result<Settings> {
    let sql = "SELECT value FROM settings WHERE id = 1";
    let stored: Option<String> = store.connection.query_row(sql, [], |row| row.get(0)).optional()?;

    let Some(stored) = stored else {
        return Ok(Settings::default());
    };

    Ok(serde_json::from_str(&stored)?)
}

/// Stores the settings, refusing values that make no sense.
pub fn save_settings(store: &Store, settings: &Settings) -> Result<()> {
    // Zero days would call everything stale, including today's work.
    if settings.stale_after_days < 1 || settings.scan_every_hours < 1 {
        bail!("days and hours have to be at least 1");
    }

    settings.rules.validate()?;

    let sql = "INSERT INTO settings (id, value) VALUES (1, ?1) ON CONFLICT (id) DO UPDATE SET value = ?1";
    store.connection.execute(sql, params![serde_json::to_string(settings)?])?;

    Ok(())
}
