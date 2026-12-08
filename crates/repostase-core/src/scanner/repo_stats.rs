use std::path::PathBuf;

use crate::code::LanguageStats;
use crate::size::SizeBreakdown;
use crate::sweep::{Artifact, KeptArtifact};

// This is the one shape the rest of the system works with: the store saves it, the
// plan reads it and the UI will show it. A scan only gathers facts here. Whether a
// repository is stale is judged later, by the plan.
/// Everything one scan learned about a repository.
pub struct RepoStats {
    pub path: PathBuf,
    /// Unix time of the HEAD commit.
    pub last_commit: Option<i64>,
    /// Unix time of the HEAD commit or the newest tracked file, whichever is later.
    pub last_activity: Option<i64>,
    pub commits: u64,
    pub branches: u64,
    pub uncommitted_files: u64,
    pub unpushed: bool,
    pub sizes: SizeBreakdown,
    pub files: u64,
    pub languages: Vec<LanguageStats>,
    pub artifacts: Vec<Artifact>,
    /// Build output left alone, counted under `sizes.other`.
    pub kept: Vec<KeptArtifact>,
}

impl RepoStats {
    /// Lines of code across all languages.
    pub fn lines(&self) -> u64 {
        // Derived instead of stored, so it can never disagree with `languages`.
        self.languages.iter().map(|language| language.lines).sum()
    }
}
