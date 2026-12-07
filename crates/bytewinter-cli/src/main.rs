//! The `bytewinter` command.
//!
//! It exists so the core can be used and verified without a GUI: this is how we
//! check the plan against real repositories before anything is ever deleted.

mod commands;
mod format;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

// clap builds the argument parser and the `--help` text from these two types. The
// `///` comments on the variants and fields are what users read there.
#[derive(Parser)]
#[command(name = "bytewinter", version, about = "Reclaim space from quiet repositories")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Scan the roots for repositories and store a snapshot of their statistics.
    Scan {
        #[arg(required = true)]
        roots: Vec<PathBuf>,
        /// Database file; defaults to the app's Application Support folder.
        #[arg(long)]
        db: Option<PathBuf>,
    },
    /// Show what a sweep would remove. Nothing is deleted.
    Plan {
        #[arg(required = true)]
        roots: Vec<PathBuf>,
        /// A repository is stale after this many days without activity.
        #[arg(long, default_value_t = 90)]
        stale_days: i64,
    },
}

fn main() -> ExitCode {
    let outcome = match Cli::parse().command {
        Command::Scan { roots, db } => commands::scan(&roots, db),
        Command::Plan { roots, stale_days } => commands::plan(&roots, stale_days),
    };

    // Errors are handled in this one place, so commands can simply use `?`. The
    // non-zero exit code lets scripts notice a failure.
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("bytewinter: {error:#}");
            ExitCode::FAILURE
        }
    }
}
