use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};
use bytewinter_core::store::{default_store_path, load_settings, open_store};

use super::describe_error::describe_error;

// Looked for in this order while the settings name no editor.
const KNOWN: [&str; 8] =
    ["Visual Studio Code", "Cursor", "Zed", "Sublime Text", "Nova", "WebStorm", "RustRover", "Xcode"];

/// Opens a repository in the user's editor.
#[tauri::command(async)]
pub fn edit_repo(repo: PathBuf) -> Result<(), String> {
    open_in_editor(&repo).map_err(describe_error)
}

fn open_in_editor(repo: &Path) -> Result<()> {
    let chosen = load_settings(&open_store(&default_store_path()?)?)?.editor;
    let editor = if chosen.is_empty() { installed_editor()? } else { chosen };

    // `open -a` finds the application by name, wherever it is installed.
    let status = Command::new("open").arg("-a").arg(&editor).arg(repo).status()?;
    if !status.success() {
        bail!("could not open {editor}");
    }

    Ok(())
}

fn installed_editor() -> Result<String> {
    let found = KNOWN.iter().find(|name| Path::new("/Applications").join(format!("{name}.app")).exists());
    let editor = found.context("no editor found: name one in Settings")?;

    Ok((*editor).to_owned())
}
