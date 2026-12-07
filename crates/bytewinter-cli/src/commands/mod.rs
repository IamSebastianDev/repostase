//! One module per subcommand. They only call the core and print; anything that
//! decides something belongs in the core, where the app can use it too.

mod plan;
mod print_failures;
mod scan;

pub use plan::plan;
pub use scan::scan;
