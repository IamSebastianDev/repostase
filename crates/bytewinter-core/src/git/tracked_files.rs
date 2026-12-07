use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use anyhow::Result;

use super::run_git::run_git;

/// Paths of every tracked file, relative to the repository root.
///
/// This list is the backbone of the safety story: whatever git tracks is source
/// code, and a folder containing any of it is never regenerable.
pub fn tracked_files(repo: &Path) -> Result<Vec<PathBuf>> {
    // `-z` separates paths with a zero byte instead of a newline, and stops git
    // from quoting unusual characters. Names with spaces or newlines survive.
    let stdout = run_git(repo, &["ls-files", "-z"])?;
    let names = stdout.split(|&byte| byte == 0).filter(|name| !name.is_empty());

    // `OsStr::from_bytes` takes the bytes as they are, so a file name that is not
    // valid UTF-8 still matches the file on disk. It is Unix-only, which is fine
    // for a macOS app.
    Ok(names.map(|name| PathBuf::from(OsStr::from_bytes(name))).collect())
}
