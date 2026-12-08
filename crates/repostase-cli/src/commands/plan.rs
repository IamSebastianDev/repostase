use anyhow::Result;

use super::prepare_plan::{PlanArgs, prepare_plan};
use super::print_failures::print_failures;
use super::print_plan::print_plan;

/// Prints what a sweep would remove right now. Deletes nothing.
pub fn plan(args: PlanArgs) -> Result<()> {
    let (_, prepared) = prepare_plan(args)?;

    println!("Sweep plan (dry run, nothing is deleted)");
    print_plan(&prepared.plan, prepared.now);
    print_failures(&prepared.report.failures);
    Ok(())
}
