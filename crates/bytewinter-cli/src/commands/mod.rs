//! One module per subcommand. They only call the core and print; anything that
//! decides something belongs in the core, where the app can use it too.

mod cancel_on_interrupt;
mod plan;
mod prepare_plan;
mod print_failures;
mod print_plan;
mod resolve_paths;
mod restore;
mod scan;
mod sweep;

pub use plan::plan;
pub use prepare_plan::PlanArgs;
pub use restore::restore;
pub use scan::scan;
pub use sweep::sweep;
