use super::ecosystem::Ecosystem;
use crate::rebuild::{Recipe, gradle_recipe, no_recipe, node_recipe, python_recipe, rust_recipe, swift_recipe};

type Row = (&'static str, &'static [&'static str], &'static [&'static str], Recipe, bool);

// `dist/`, a `build/` without a Gradle marker and CMake build folders sometimes
// hold files people made by hand, so they start switched off.
const ROWS: [Row; 8] = [
    ("Rust", &["Cargo.toml"], &["target"], rust_recipe, true),
    ("Node", &["package.json"], &["node_modules", ".next", ".nuxt", ".svelte-kit"], node_recipe, true),
    (
        "Python",
        &["pyproject.toml", "requirements.txt"],
        &[".venv", "__pycache__", ".pytest_cache"],
        python_recipe,
        true,
    ),
    ("Swift", &["Package.swift"], &[".build"], swift_recipe, true),
    ("Gradle", &["build.gradle", "build.gradle.kts"], &["build", ".gradle"], gradle_recipe, true),
    ("dist", &["package.json"], &["dist"], no_recipe, false),
    ("build", &["package.json"], &["build"], no_recipe, false),
    ("CMake", &["CMakeLists.txt"], &["build", "cmake-build-debug", "cmake-build-release"], no_recipe, false),
];

/// The toolchains that come with the app.
pub fn built_in_ecosystems() -> Vec<Ecosystem> {
    ROWS.iter().map(to_ecosystem).collect()
}

fn to_ecosystem(row: &Row) -> Ecosystem {
    let &(name, markers, directories, recipe, default_on) = row;

    Ecosystem { name: name.to_owned(), markers: owned(markers), directories: owned(directories), recipe, default_on }
}

fn owned(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}
