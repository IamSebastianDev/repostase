use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};

/// Runs `git -C <repo> <args>` and returns its stdout as raw bytes.
pub fn run_git(repo: &Path, args: &[&str]) -> Result<Vec<u8>> {
    // We shell out to git instead of linking libgit2: it behaves exactly like the
    // tool the user already trusts, global ignore rules included, and a failing
    // command can be reproduced in a terminal. `-C` spares us from changing the
    // working directory of our own process, which all threads share.
    let mut command = Command::new("git");
    command.arg("-C").arg(repo).args(args);
    let output = command.output().context("run git")?;

    // Git's own message goes into the error, so a failed scan explains itself.
    if !output.status.success() {
        let command_line = args.join(" ");
        let stderr = String::from_utf8_lossy(&output.stderr);
        bail!("git {command_line} failed in {}: {}", repo.display(), stderr.trim());
    }

    // File names are not guaranteed to be valid UTF-8, so the callers decide how to
    // read the bytes.
    Ok(output.stdout)
}
