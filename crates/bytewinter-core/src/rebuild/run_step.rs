use std::io::{BufRead, BufReader, Read};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread;
use std::time::Duration;

use anyhow::{Context, Result, bail};

use super::rebuild_step::RebuildStep;

// How often we look at the cancel flag while a command is silent.
const POLL: Duration = Duration::from_millis(100);

/// How a step ended, if it did not fail.
#[derive(Debug, PartialEq, Eq)]
pub enum StepStatus {
    Succeeded,
    Cancelled,
}

/// Where and how a step runs.
pub struct StepRun<'a> {
    pub repo: &'a Path,
    /// Set to stop the step.
    pub cancel: &'a AtomicBool,
    /// Replaces `PATH` when looking for the build tools.
    pub search_path: Option<&'a str>,
}

/// Runs one step, handing each line of output to `on_output` until it finishes or
/// is cancelled.
pub fn run_step(run: &StepRun, step: &RebuildStep, on_output: &mut dyn FnMut(&str)) -> Result<StepStatus> {
    let mut child = spawn(run, step)?;

    // Stdout and stderr are read on their own threads into one channel. Reading
    // them one after the other would stall a command that fills the second pipe.
    let (sender, lines) = mpsc::channel();
    forward_lines(child.stdout.take(), sender.clone());
    forward_lines(child.stderr.take(), sender);

    // The channel disconnects once both pipes are closed. Waiting with a timeout
    // lets us react to a cancel even while a compiler says nothing for minutes.
    loop {
        if run.cancel.load(Ordering::SeqCst) {
            stop(&mut child)?;
            return Ok(StepStatus::Cancelled);
        }

        match lines.recv_timeout(POLL) {
            Ok(line) => on_output(&line),
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }

    let status = child.wait()?;
    if !status.success() {
        bail!("`{}` failed with {status}", step.program);
    }

    Ok(StepStatus::Succeeded)
}

/// Starts the command of a step.
fn spawn(run: &StepRun, step: &RebuildStep) -> Result<Child> {
    // A program given as a path (`.venv/bin/python`) is resolved against the step's
    // folder ourselves, since Rust leaves that case to the platform.
    let directory = run.repo.join(&step.directory);
    let program = if step.program.contains('/') { directory.join(&step.program) } else { step.program.clone().into() };

    // Its own process group, so cancelling reaches the whole tree (cargo starts
    // rustc, npm starts scripts). No stdin: nobody is there to answer a prompt.
    let mut command = Command::new(program);
    command.args(&step.args).current_dir(directory).process_group(0);
    command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());

    // On Unix the program is looked up in the `PATH` given to the command.
    if let Some(search_path) = run.search_path {
        command.env("PATH", search_path);
    }

    command.spawn().with_context(|| format!("start `{}`", step.program))
}

/// Sends every line of a stream into the channel, on a background thread.
fn forward_lines(stream: Option<impl Read + Send + 'static>, sender: Sender<String>) {
    let Some(stream) = stream else {
        return;
    };

    // Build tools may print bytes that are not UTF-8, so lines are split as bytes.
    thread::spawn(move || {
        for line in BufReader::new(stream).split(b'\n').map_while(Result::ok) {
            if sender.send(String::from_utf8_lossy(&line).into_owned()).is_err() {
                break;
            }
        }
    });
}

/// Terminates the step's whole process group.
fn stop(child: &mut Child) -> Result<()> {
    // Signalling a group from Rust would need `unsafe`, which we forbid, so `pkill`
    // does it. The group id equals the child's process id.
    let group = child.id().to_string();
    Command::new("pkill").args(["-TERM", "-g", &group]).status().context("stop the rebuild")?;
    child.wait()?;

    Ok(())
}
