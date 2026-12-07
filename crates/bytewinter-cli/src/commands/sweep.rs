use anyhow::Result;
use bytewinter_core::store::open_store;
use bytewinter_core::sweep::{SweepOutcome, SweepRequest, execute_sweep};

use super::prepare_plan::{PlanArgs, PreparedPlan, prepare_plan};
use super::print_failures::print_failures;
use super::print_plan::print_plan;
use crate::format::format_bytes;

/// Shows the plan and, only when `confirmed`, deletes what it lists.
pub fn sweep(args: PlanArgs, confirmed: bool) -> Result<()> {
    let prepared = prepare_plan(args)?;
    print_plan(&prepared.plan, prepared.now);
    print_failures(&prepared.report.failures);

    // Deleting is never the default. Without `--yes` this is only a dry run.
    if !confirmed {
        println!("\nNothing was deleted. Run again with --yes to remove the folders above, permanently.");
        return Ok(());
    }

    let PreparedPlan { roots, store_path, config, plan, now, .. } = prepared;
    let store = open_store(&store_path)?;
    let outcome = execute_sweep(&store, &SweepRequest { roots: &roots, plan: &plan, config: &config, now })?;

    print_outcome(&outcome);
    Ok(())
}

/// Prints what a sweep did.
fn print_outcome(outcome: &SweepOutcome) {
    println!("\nRemoved {} folders, freed {}", outcome.removed.len(), format_bytes(outcome.freed_bytes()));

    for refusal in &outcome.refused {
        eprintln!("left in place {}: {}", refusal.path.display(), refusal.reason);
    }
}
