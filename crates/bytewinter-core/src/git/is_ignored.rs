use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};

/// Asks git whether `path` (relative to the repository) is ignored.
///
/// We ask git instead of reading `.gitignore` ourselves. Ignore rules nest,
/// negate each other and come from global config too, and a wrong answer here
/// could delete something the user cares about.
///
/// This does not go through `run_git`, because `check-ignore` answers with its
/// exit code: 0 means ignored, 1 means not ignored. Only anything else is an
/// actual failure.
pub fn is_ignored(repo: &Path, path: &Path) -> Result<bool> {
    let mut command = Command::new("git");
    command.arg("-C").arg(repo);
    // `--` ends the options, so a folder whose name starts with a dash is not
    // mistaken for a flag.
    command.args(["check-ignore", "--quiet", "--"]).arg(path);

    let status = command.status().context("run git check-ignore")?;

    match status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        // Failing loudly is the safe choice: guessing could mean deleting.
        code => bail!("git check-ignore failed in {} with {code:?}", repo.display()),
    }
}
