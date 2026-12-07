use anyhow::Result;
use bytewinter_core::job::{Job, Progress};
use bytewinter_core::store::open_store;
use bytewinter_core::sweep::{PreparedSweep, SweepOutcome, SweepRequest, execute_sweep};

use super::cancel_on_interrupt::cancel_on_interrupt;
use super::prepare_plan::{PlanArgs, prepare_plan};
use super::print_failures::print_failures;
use super::print_plan::print_plan;
use crate::format::format_bytes;

/// Shows the plan and, only when `confirmed`, deletes what it lists.
pub fn sweep(args: PlanArgs, confirmed: bool) -> Result<()> {
    let (store_path, prepared) = prepare_plan(args)?;
    print_plan(&prepared.plan, prepared.now);
    print_failures(&prepared.report.failures);

    // Deleting is never the default. Without `--yes` this is only a dry run.
    if !confirmed {
        println!("\nDry run. Add --yes to delete these folders permanently.");
        return Ok(());
    }

    let PreparedSweep { roots, config, plan, now, .. } = prepared;
    let store = open_store(&store_path)?;
    let cancel = cancel_on_interrupt()?;
    let job = Job { cancel: &cancel, on_progress: &print_progress };
    let request = SweepRequest { roots: &roots, plan: &plan, config: &config, now, job: &job };
    let outcome = execute_sweep(&store, &request)?;

    print_outcome(&outcome);
    if job.is_cancelled() {
        println!("Stopped early; the remaining repositories are untouched.");
    }
    Ok(())
}

/// Prints each repository as the sweep gets through it.
fn print_progress(Progress { done, total, path }: Progress) {
    println!("[{done}/{total}] {}", path.display());
}

/// Prints what a sweep did.
fn print_outcome(outcome: &SweepOutcome) {
    println!("\nRemoved {} folders, freed {}", outcome.removed.len(), format_bytes(outcome.freed_bytes()));

    for refusal in &outcome.refused {
        let what = if refusal.freed > 0 { "partly deleted" } else { "not removed" };
        eprintln!("{what} {}: {}", refusal.path.display(), refusal.reason);
    }
}
