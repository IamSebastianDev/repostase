use std::path::PathBuf;
use std::process::ExitCode;

use bytewinter_core::scanner::find_repos;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "bytewinter",
    version,
    about = "Reclaim space from quiet repositories"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List the git repositories below a root.
    Scan { root: PathBuf },
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("bytewinter: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> std::io::Result<()> {
    match cli.command {
        Command::Scan { root } => {
            find_repos(&root)?
                .iter()
                .for_each(|repo| println!("{}", repo.display()));
            Ok(())
        }
    }
}
