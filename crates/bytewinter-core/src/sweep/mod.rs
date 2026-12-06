//! What can be swept, and what a sweep would do.

mod ecosystem;
mod find_artifacts;
mod plan_sweep;

pub use ecosystem::{ALLOWLIST, Ecosystem};
pub use find_artifacts::{Artifact, find_artifacts};
pub use plan_sweep::{Plan, PlanConfig, PlanItem, SkipReason, Skipped, plan_sweep};
