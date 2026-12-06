use std::io;
use std::path::{Path, PathBuf};

use super::find_repos::find_repos;

/// The repositories below `repo`, not including `repo` itself.
pub fn nested_repos(repo: &Path) -> io::Result<Vec<PathBuf>> {
    Ok(find_repos(repo)?
        .into_iter()
        .filter(|path| path != repo)
        .collect())
}
