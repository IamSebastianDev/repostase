use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use anyhow::Result;

use super::run_git::run_git;

/// Lists every tracked file, relative to the repository root.
pub fn tracked_files(repo: &Path) -> Result<Vec<PathBuf>> {
    // This list is the backbone of the safety story: what git tracks is source, and
    // a folder containing any of it is never regenerable. `-z` separates names with
    // a zero byte and stops git from quoting them, so unusual names survive.
    let stdout = run_git(repo, &["ls-files", "-z"])?;
    let names = stdout.split(|&byte| byte == 0).filter(|name| !name.is_empty());

    // We take the bytes as they are, so a name that is not valid UTF-8 still
    // matches the file on disk. This is Unix-only, which is fine for a macOS app.
    Ok(names.map(|name| PathBuf::from(OsStr::from_bytes(name))).collect())
}
