use std::path::Path;
use std::process::Command;

// Git lets these variables override where it looks. Inherited from a hook or a
// shell, they would make it answer for a different repository than the one asked.
const OVERRIDES: [&str; 4] = ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR"];

/// Builds a git command that acts on the repository at `repo`.
pub fn git_command(repo: &Path) -> Command {
    // `-C` spares us from changing the working directory of our own process, which
    // all threads share.
    let mut command = Command::new("git");
    command.arg("-C").arg(repo);

    for name in OVERRIDES {
        command.env_remove(name);
    }

    command
}
