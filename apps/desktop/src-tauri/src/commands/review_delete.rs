use std::path::{Path, PathBuf};

use anyhow::{Result, anyhow};
use bytewinter_core::removal::preview_removal;
use bytewinter_core::store::{default_store_path, open_store};
use serde_json::Value;
use tauri::State;

use super::describe_error::describe_error;
use super::session::Session;

/// Says what deleting a repository would lose, and remembers it for the confirmation.
#[tauri::command(async)]
pub fn review_delete(session: State<Session>, repo: PathBuf) -> Result<Value, String> {
    preview(&session, &repo).map_err(describe_error)
}

fn preview(session: &Session, repo: &Path) -> Result<Value> {
    let _job = session.start_job()?;
    let preview = preview_removal(&open_store(&default_store_path()?)?, repo)?;
    let answer = serde_json::to_value(&preview)?;

    let mut removal = session.removal.lock().map_err(|_| anyhow!("the previous job crashed"))?;
    *removal = Some(preview);

    Ok(answer)
}
