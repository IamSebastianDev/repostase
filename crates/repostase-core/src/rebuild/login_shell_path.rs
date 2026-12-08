use std::env;
use std::process::{Command, Stdio};

// An app started from Finder gets only the system's own `PATH`, without cargo,
// npm or anything Homebrew installed. The user's shell knows where those are.
/// Returns the `PATH` of the user's login shell, if it can be asked.
pub fn login_shell_path() -> Option<String> {
    // Interactive as well as login, because version managers such as nvm set
    // themselves up in the interactive startup file.
    let shell = env::var("SHELL").unwrap_or_else(|_| "/bin/zsh".to_owned());
    let mut command = Command::new(shell);
    command.args(["-ilc", "printf '\\n%s' \"$PATH\""]).stdin(Stdio::null());
    let output = command.output().ok()?;

    // Startup files may print things of their own, so only the last line counts.
    let text = String::from_utf8_lossy(&output.stdout);
    let path = text.lines().last()?.trim();

    (!path.is_empty()).then(|| path.to_owned())
}
