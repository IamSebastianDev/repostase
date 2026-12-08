use std::path::Path;

use crate::rebuild::rebuild_step::RebuildStep;

/// Recreates a removed virtual environment and installs into it.
pub fn python_recipe(repo: &Path, artifact: &Path) -> Vec<RebuildStep> {
    // The caches reappear by themselves; only `.venv/` needs rebuilding.
    if !artifact.ends_with(".venv") {
        return Vec::new();
    }
    let folder = artifact.parent().unwrap_or(Path::new(""));
    let has = |file: &str| repo.join(folder).join(file).is_file();

    // Projects with a lockfile are restored by the tool that wrote it.
    if has("uv.lock") {
        return vec![RebuildStep::new(folder, "uv", &["sync"])];
    }
    if has("poetry.lock") {
        return vec![RebuildStep::new(folder, "poetry", &["install"])];
    }

    // Otherwise we create the environment and install what the project declares.
    let create = RebuildStep::new(folder, "python3", &["-m", "venv", ".venv"]);
    let source: &[&str] = if has("requirements.txt") { &["-r", "requirements.txt"] } else { &["-e", "."] };
    let args = [&["-m", "pip", "install"], source].concat();

    vec![create, RebuildStep::new(folder, ".venv/bin/python", &args)]
}
