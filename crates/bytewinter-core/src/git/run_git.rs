use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};

/// Runs `git -C <repo> <args>` and returns its stdout.
///
/// We shell out to the `git` binary instead of linking libgit2 on purpose. It
/// behaves exactly like the tool the user already trusts, including their global
/// ignore rules, which matters when the answer decides what gets deleted. And a
/// failing command can be copied into a terminal and reproduced by hand.
///
/// Stdout comes back as raw bytes, because file names are not guaranteed to be
/// valid UTF-8. Each caller decides how to read them.
pub fn run_git(repo: &Path, args: &[&str]) -> Result<Vec<u8>> {
    // `-C` makes git act as if started inside the repository, so we never have to
    // change the working directory of our own process (which threads share).
    let mut command = Command::new("git");
    command.arg("-C").arg(repo).args(args);

    let output = command.output().context("run git")?;

    // A non-zero exit is turned into an error carrying git's own message, so a
    // failed scan explains itself.
    if !output.status.success() {
        let command_line = args.join(" ");
        let stderr = String::from_utf8_lossy(&output.stderr);
        bail!("git {command_line} failed in {}: {}", repo.display(), stderr.trim());
    }

    Ok(output.stdout)
}
