use std::path::PathBuf;

use anyhow::Result;
use bytewinter_core::store::{Settings, default_store_path, load_roots, load_settings, open_store};
use bytewinter_core::store::{pinned_repos, save_settings};
use serde_json::{Value, json};

use super::describe_error::describe_error;

/// Returns the settings with the folders and pins that go with them.
#[tauri::command]
pub fn get_settings() -> Result<Value, String> {
    read().map_err(describe_error)
}

/// Stores new settings.
#[tauri::command]
pub fn update_settings(settings: Settings) -> Result<(), String> {
    write(&settings).map_err(describe_error)
}

fn read() -> Result<Value> {
    let store = open_store(&default_store_path()?)?;
    let mut pins: Vec<PathBuf> = pinned_repos(&store)?.into_iter().collect();
    pins.sort();

    Ok(json!({ "settings": load_settings(&store)?, "roots": load_roots(&store)?, "pins": pins }))
}

fn write(settings: &Settings) -> Result<()> {
    save_settings(&open_store(&default_store_path()?)?, settings)
}
