use std::path::Path;

use tokei::{Config, Language, LanguageType, Languages};

/// Lines of code for one language.
pub struct LanguageStats {
    pub name: String,
    pub files: u64,
    pub lines: u64,
}

/// Counts files and lines of code per language.
///
/// We use tokei as a library rather than counting ourselves: telling comments
/// from code across dozens of languages is a project of its own. It also respects
/// `.gitignore`, which keeps dependencies and build output out of the numbers
/// without us having to list them.
///
/// `excluded` holds paths relative to the repository, used for nested
/// repositories that are counted on their own.
pub fn count_code(repo: &Path, excluded: &[&str]) -> Vec<LanguageStats> {
    let mut languages = Languages::new();
    languages.get_statistics(&[repo], excluded, &Config::default());

    let mut stats: Vec<_> = languages.iter().map(to_language_stats).collect();

    // Biggest language first, which is the order the dashboard shows them in. The
    // name breaks ties so two runs over the same files give the same list.
    stats.sort_by(|a, b| b.lines.cmp(&a.lines).then_with(|| a.name.cmp(&b.name)));
    stats
}

/// Translates tokei's shape into ours, so nothing outside this file depends on
/// tokei's types and we could swap it out later.
fn to_language_stats((language, report): (&LanguageType, &Language)) -> LanguageStats {
    LanguageStats {
        name: language.name().to_owned(),
        files: report.reports.len() as u64,
        // Code only. Blank lines and comments are not what people mean by "lines
        // of code".
        lines: report.code as u64,
    }
}
