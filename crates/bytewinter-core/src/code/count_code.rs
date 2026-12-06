use std::path::Path;

use tokei::{Config, Languages};

/// Lines of code for one language.
pub struct LanguageStats {
    pub name: String,
    pub files: u64,
    pub lines: u64,
}

/// Counts files and lines of code per language with tokei. Tokei respects
/// `.gitignore`, so build output and dependencies stay out of the numbers.
/// Lines are code only: blanks and comments are not "lines of code".
/// `excluded` holds paths relative to the repository, such as nested repositories.
pub fn count_code(repo: &Path, excluded: &[&str]) -> Vec<LanguageStats> {
    let mut languages = Languages::new();
    languages.get_statistics(&[repo], excluded, &Config::default());

    let mut stats: Vec<_> = languages
        .iter()
        .map(|(language, report)| LanguageStats {
            name: language.name().to_owned(),
            files: report.reports.len() as u64,
            lines: report.code as u64,
        })
        .collect();

    stats.sort_by(|a, b| b.lines.cmp(&a.lines).then_with(|| a.name.cmp(&b.name)));
    stats
}
