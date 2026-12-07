use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use anyhow::Result;

use super::run_git::run_git;

/// Returns whether git treats `path` itself as the root of a repository.
pub fn is_repository_root(path: &Path) -> Result<bool> {
    // A broken or leftover `.git` is skipped by git, which then climbs up and
    // answers for the parent repository. Facts about the wrong repository must
    // never decide what gets deleted, so we ask git where it thinks it is.
    let stdout = run_git(path, &["rev-parse", "--show-toplevel"])?;
    let line = stdout.strip_suffix(b"\n").unwrap_or(&stdout);
    let toplevel = Path::new(OsStr::from_bytes(line));

    // Both sides are resolved first, since macOS reaches `/var` through a symlink.
    Ok(toplevel.canonicalize()? == path.canonicalize()?)
}
