use std::io;
use std::path::{Path, PathBuf};

use super::find_repos::find_repos;

/// Lists the repositories below `repo`, without `repo` itself.
pub fn nested_repos(repo: &Path) -> io::Result<Vec<PathBuf>> {
    // Reusing the scanner's search keeps one definition of what a repository is.
    let mut repos = find_repos(repo)?.repos;
    repos.retain(|path| path != repo);

    Ok(repos)
}
