use std::io;
use std::path::{Path, PathBuf};

use super::find_repos::find_repos;

/// The repositories below `repo`, not including `repo` itself.
///
/// A repository needs to know these so it can keep its hands off them. We reuse
/// the scanner's own search, so "what counts as a repository" is defined once.
pub fn nested_repos(repo: &Path) -> io::Result<Vec<PathBuf>> {
    let mut repos = find_repos(repo)?;
    repos.retain(|path| path != repo);

    Ok(repos)
}
