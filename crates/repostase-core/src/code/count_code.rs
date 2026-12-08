use std::path::Path;

use tokei::{Config, Language, LanguageType, Languages};

/// Files and lines of code for one language.
pub struct LanguageStats {
    pub name: String,
    pub files: u64,
    /// Lines of code, without comments and blanks.
    pub lines: u64,
    pub comments: u64,
    pub blanks: u64,
}

/// Counts files and lines of code per language, skipping the `excluded` paths
/// (relative to the repository).
pub fn count_code(repo: &Path, excluded: &[&str]) -> Vec<LanguageStats> {
    // We use tokei instead of counting ourselves: telling comments from code across
    // dozens of languages is a project of its own. It also respects `.gitignore`,
    // which keeps dependencies and build output out of the numbers.
    let mut languages = Languages::new();
    languages.get_statistics(&[repo], excluded, &Config::default());

    // Biggest language first, the order the dashboard shows them in. The name
    // breaks ties, so two runs over the same files give the same list.
    let mut stats: Vec<_> = languages.iter().map(to_language_stats).collect();
    stats.sort_by(|a, b| b.lines.cmp(&a.lines).then_with(|| a.name.cmp(&b.name)));
    stats
}

/// Converts a tokei report into [`LanguageStats`].
fn to_language_stats((language, report): (&LanguageType, &Language)) -> LanguageStats {
    // Nothing outside this file should depend on tokei's types, so that we could
    // swap it out. "Lines" means code only, without blanks and comments.
    let name = language.name().to_owned();
    let files = report.reports.len() as u64;
    let (lines, comments, blanks) = (report.code as u64, report.comments as u64, report.blanks as u64);

    LanguageStats { name, files, lines, comments, blanks }
}
