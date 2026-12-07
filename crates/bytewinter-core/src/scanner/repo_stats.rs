use std::path::PathBuf;

use crate::code::LanguageStats;
use crate::size::SizeBreakdown;
use crate::sweep::Artifact;

/// Everything one scan learned about a repository.
///
/// This is the one shape the rest of the system works with: the store saves it,
/// the plan reads it and the UI will show it. A scan gathers facts here and makes
/// no judgement; whether a repository is stale is decided later, by the plan.
pub struct RepoStats {
    pub path: PathBuf,
    /// Unix time of the HEAD commit.
    pub last_commit: Option<i64>,
    /// The later of the HEAD commit and the newest tracked file. Editing a file
    /// without committing it still counts as work on the repository.
    pub last_activity: Option<i64>,
    pub commits: u64,
    pub branches: u64,
    pub uncommitted_files: u64,
    pub unpushed: bool,
    pub sizes: SizeBreakdown,
    pub files: u64,
    pub languages: Vec<LanguageStats>,
    pub artifacts: Vec<Artifact>,
}

impl RepoStats {
    /// Derived instead of stored, so it can never disagree with `languages`.
    pub fn lines(&self) -> u64 {
        self.languages.iter().map(|language| language.lines).sum()
    }
}
