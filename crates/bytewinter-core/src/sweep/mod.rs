//! What can be swept, and what a sweep would do.

mod ecosystem;
mod execute_sweep;
mod find_artifacts;
mod is_safe_to_delete;
mod load_plan_config;
mod plan_sweep;
mod prepare_repo_sweep;
mod prepare_sweep;
mod repo_state;

pub use ecosystem::{ALLOWLIST, Ecosystem};
pub use execute_sweep::{Refusal, SweepOutcome, SweepRequest, execute_sweep};
pub use find_artifacts::{Artifact, Findings, KeptArtifact, find_artifacts};
pub use load_plan_config::load_plan_config;
pub use plan_sweep::{Kept, Plan, PlanConfig, PlanItem, SkipReason, Skipped, plan_sweep};
pub use prepare_repo_sweep::prepare_repo_sweep;
pub use prepare_sweep::{PrepareRequest, PreparedSweep, prepare_sweep};
pub use repo_state::{RepoFacts, RepoState, repo_state, state_of};
