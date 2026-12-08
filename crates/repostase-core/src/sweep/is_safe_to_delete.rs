use std::path::{Path, PathBuf};

/// Returns whether `target` may be deleted at all.
pub fn is_safe_to_delete(repo: &Path, target: &Path, roots: &[PathBuf]) -> bool {
    // This repeats what artifact detection already ensures. It is deliberately
    // independent of it: the last line before an irreversible delete should not
    // depend on every earlier step being right. A path that cannot be resolved is
    // never safe.
    let (Ok(repo), Ok(target)) = (repo.canonicalize(), target.canonicalize()) else {
        return false;
    };

    // Resolving symlinks first means a link pointing elsewhere lands outside the
    // repository and fails here.
    let Ok(inside) = target.strip_prefix(&repo) else {
        return false;
    };
    let is_repo_root = inside.as_os_str().is_empty();
    let is_git_data = inside.components().any(|part| part.as_os_str() == ".git");

    // A scan root is something the user pointed us at, never something to remove,
    // and neither is a folder containing one.
    let mut resolved_roots = roots.iter().filter_map(|root| root.canonicalize().ok());
    let holds_scan_root = resolved_roots.any(|root| root.starts_with(&target));

    !is_repo_root && !is_git_data && !holds_scan_root
}
