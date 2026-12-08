use crate::rebuild::Recipe;

// A directory only counts when it sits next to a marker: `target/` beside a
// `Cargo.toml` is Rust build output, `target/` anywhere else is not ours to judge.
// This is plain data and the engine knows no toolchain by name, so supporting a
// new one means adding a row, here or in the settings.
/// A toolchain whose build output can be regenerated.
#[derive(Clone)]
pub struct Ecosystem {
    pub name: String,
    /// Files that identify the toolchain.
    pub markers: Vec<String>,
    /// Build output found next to a marker.
    pub directories: Vec<String>,
    /// Returns the steps that recreate one of the directories.
    pub recipe: Recipe,
    /// Whether it is swept unless the settings say otherwise.
    pub default_on: bool,
}
