use std::collections::BTreeMap;

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};

/// A folder the user added to the allowlist.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomRule {
    /// The folder to remove.
    pub directory: String,
    /// The file that has to sit next to it.
    pub marker: String,
}

/// The user's changes to the allowlist.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rules {
    /// Built-in toolchains switched on or off, by name.
    pub toggled: BTreeMap<String, bool>,
    pub custom: Vec<CustomRule>,
}

impl Rules {
    /// Refuses rules that could name anything but a single file or folder.
    pub fn validate(&self) -> Result<()> {
        for CustomRule { directory, marker } in &self.custom {
            if !is_plain_name(directory) || !is_plain_name(marker) {
                bail!("invalid rule \"{directory} {marker}\": expected a folder name and a file name, without paths");
            }
        }

        Ok(())
    }
}

// A path could reach outside the folder the marker is in, and `.git` is never
// build output.
fn is_plain_name(name: &str) -> bool {
    !matches!(name, "" | "." | ".." | ".git") && !name.contains('/')
}
