use std::path::Path;

use anyhow::{Context, Result, bail};

use super::git_command::git_command;

/// Returns whether git ignores `path`, given relative to the repository root.
pub fn is_ignored(repo: &Path, path: &Path) -> Result<bool> {
    // We ask git instead of reading `.gitignore` ourselves, because ignore rules
    // nest and negate each other, and a wrong answer could delete something. `--`
    // ends the options, so a name starting with a dash is not read as a flag.
    let mut command = git_command(repo);
    command.args(["check-ignore", "--quiet", "--"]).arg(path);
    let status = command.status().context("run git check-ignore")?;

    // `check-ignore` answers through its exit code (0 ignored, 1 not), so this does
    // not go through `run_git`. Anything else is a real failure and we stop rather
    // than guess.
    match status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        code => bail!("git check-ignore failed in {} with {code:?}", repo.display()),
    }
}
