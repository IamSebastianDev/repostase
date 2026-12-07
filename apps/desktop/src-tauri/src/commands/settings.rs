use std::path::PathBuf;

use anyhow::Result;
use bytewinter_core::schedule::next_run;
use bytewinter_core::store::{Settings, default_store_path, load_roots, load_settings, open_store};
use bytewinter_core::store::{pinned_repos, save_settings};
use bytewinter_core::sweep::rule_choices;
use serde_json::{Value, json};
use tauri::AppHandle;
use tauri_plugin_autostart::ManagerExt;

use super::describe_error::describe_error;

/// Returns the settings with the folders, pins and schedule that go with them.
#[tauri::command]
pub fn get_settings(app: AppHandle) -> Result<Value, String> {
    read(&app).map_err(describe_error)
}

/// Stores new settings. `autostart` is left as it is when not given.
#[tauri::command]
pub fn update_settings(app: AppHandle, settings: Settings, autostart: Option<bool>) -> Result<(), String> {
    write(&app, &settings, autostart).map_err(describe_error)
}

fn read(app: &AppHandle) -> Result<Value> {
    let store = open_store(&default_store_path()?)?;
    let mut pins: Vec<PathBuf> = pinned_repos(&store)?.into_iter().collect();
    pins.sort();

    // Starting at login is the system's setting, so the system is asked for it.
    let autostart = app.autolaunch().is_enabled().unwrap_or(false);
    let (settings, roots, next_run) = (load_settings(&store)?, load_roots(&store)?, next_run(&store)?);

    let ecosystems = rule_choices(&settings.rules);
    let mut page = json!({ "settings": settings, "ecosystems": ecosystems, "roots": roots });
    page["pins"] = json!(pins);
    page["autostart"] = json!(autostart);
    page["nextRun"] = json!(next_run);

    Ok(page)
}

fn write(app: &AppHandle, settings: &Settings, autostart: Option<bool>) -> Result<()> {
    save_settings(&open_store(&default_store_path()?)?, settings)?;

    // Only an actual change touches the login items.
    let launcher = app.autolaunch();
    let enabled = launcher.is_enabled().unwrap_or(false);
    match autostart {
        Some(true) if !enabled => launcher.enable()?,
        Some(false) if enabled => launcher.disable()?,
        _ => {}
    }

    Ok(())
}
