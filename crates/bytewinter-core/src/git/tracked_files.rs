use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use anyhow::Result;

use super::run_git::run_git;

/// Paths of every tracked file, relative to the repository root.
pub fn tracked_files(repo: &Path) -> Result<Vec<PathBuf>> {
    let stdout = run_git(repo, &["ls-files", "-z"])?;

    Ok(stdout
        .split(|&byte| byte == 0)
        .filter(|path| !path.is_empty())
        .map(|path| PathBuf::from(OsStr::from_bytes(path)))
        .collect())
}
