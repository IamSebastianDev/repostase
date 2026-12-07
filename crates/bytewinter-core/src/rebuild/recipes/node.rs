use std::path::Path;

use crate::rebuild::rebuild_step::RebuildStep;

// Each package manager is recognised by its lockfile. Running npm in a pnpm or yarn
// project would write a second lockfile into the user's repository.
const LOCKFILES: [(&str, &str, &[&str]); 5] = [
    ("package-lock.json", "npm", &["ci"]),
    ("pnpm-lock.yaml", "pnpm", &["install", "--frozen-lockfile"]),
    ("yarn.lock", "yarn", &["install"]),
    ("bun.lock", "bun", &["install", "--frozen-lockfile"]),
    ("bun.lockb", "bun", &["install", "--frozen-lockfile"]),
];

/// Reinstalls the dependencies of a removed `node_modules/`.
pub fn node_recipe(repo: &Path, artifact: &Path) -> Vec<RebuildStep> {
    // `.next/` and friends reappear with the next build or dev server. Only the
    // dependencies need an explicit step.
    if !artifact.ends_with("node_modules") {
        return Vec::new();
    }
    let folder = artifact.parent().unwrap_or(Path::new(""));

    // A workspace member has no lockfile of its own, so we look upwards (ending at
    // the repository root) and install where the lockfile is.
    for ancestor in folder.ancestors() {
        if let Some(step) = locked_install(repo, ancestor) {
            return vec![step];
        }
    }

    vec![RebuildStep::new(folder, "npm", &["install"])]
}

/// Returns the install step for the lockfile in `folder`, if there is one.
fn locked_install(repo: &Path, folder: &Path) -> Option<RebuildStep> {
    let found = LOCKFILES.iter().find(|(lockfile, _, _)| repo.join(folder).join(lockfile).is_file());

    found.map(|(_, program, args)| RebuildStep::new(folder, program, args))
}
