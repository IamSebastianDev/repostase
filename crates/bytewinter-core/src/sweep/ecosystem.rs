/// A toolchain whose build output can be regenerated.
///
/// A directory only counts when it sits next to one of the markers: `target/`
/// beside a `Cargo.toml` is Rust build output, `target/` anywhere else is not
/// ours to judge.
pub struct Ecosystem {
    pub name: &'static str,
    pub markers: &'static [&'static str],
    pub directories: &'static [&'static str],
}

/// The built-in allowlist. Anything not listed here is never a candidate.
pub const ALLOWLIST: [Ecosystem; 5] = [
    Ecosystem {
        name: "Rust",
        markers: &["Cargo.toml"],
        directories: &["target"],
    },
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
    Ecosystem {
        name: "Swift",
        markers: &["Package.swift"],
        directories: &[".build"],
    },
    Ecosystem {
        name: "Gradle",
        markers: &["build.gradle", "build.gradle.kts"],
        directories: &["build", ".gradle"],
    },
];
