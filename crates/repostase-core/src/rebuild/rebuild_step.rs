use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Returns the steps that recreate `artifact`, a path relative to `repo`.
pub type Recipe = fn(repo: &Path, artifact: &Path) -> Vec<RebuildStep>;

/// One command of a rebuild.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RebuildStep {
    /// Where to run it, relative to the repository root.
    pub directory: PathBuf,
    pub program: String,
    pub args: Vec<String>,
}

impl RebuildStep {
    /// Creates a step.
    pub fn new(directory: &Path, program: &str, args: &[&str]) -> Self {
        let args = args.iter().map(|arg| (*arg).to_owned()).collect();

        Self { directory: directory.to_path_buf(), program: program.to_owned(), args }
    }
}
