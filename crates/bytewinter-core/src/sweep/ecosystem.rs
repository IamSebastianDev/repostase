// A directory only counts when it sits next to a marker: `target/` beside a
// `Cargo.toml` is Rust build output, `target/` anywhere else is not ours to judge.
// This is plain data and the engine knows no toolchain by name, so supporting a
// new one means adding a row. `&'static` means the strings are baked into the
// program; once users can extend the list, they become owned strings.
/// A toolchain whose build output can be regenerated.
pub struct Ecosystem {
    pub name: &'static str,
    /// Files that identify the toolchain.
    pub markers: &'static [&'static str],
    /// Build output found next to a marker.
    pub directories: &'static [&'static str],
}

// `dist/`, a `build/` without a Gradle marker and CMake build folders are left out
// on purpose: they sometimes hold files people made by hand. The spec keeps them
// opt-in.
/// The built-in allowlist of regenerable directories.
pub const ALLOWLIST: [Ecosystem; 5] = [
    Ecosystem { name: "Rust", markers: &["Cargo.toml"], directories: &["target"] },
    Ecosystem {
        name: "Node",
        markers: &["package.json"],
        directories: &["node_modules", ".next", ".nuxt", ".svelte-kit"],
    },
    Ecosystem {
        name: "Python",
        markers: &["pyproject.toml", "requirements.txt"],
        directories: &[".venv", "__pycache__", ".pytest_cache"],
    },
    Ecosystem { name: "Swift", markers: &["Package.swift"], directories: &[".build"] },
    Ecosystem { name: "Gradle", markers: &["build.gradle", "build.gradle.kts"], directories: &["build", ".gradle"] },
];
