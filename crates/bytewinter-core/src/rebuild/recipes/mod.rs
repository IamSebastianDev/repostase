//! One recipe per toolchain.

mod gradle;
mod node;
mod python;
mod rust;
mod swift;

pub use gradle::gradle_recipe;
pub use node::node_recipe;
pub use python::python_recipe;
pub use rust::rust_recipe;
pub use swift::swift_recipe;
