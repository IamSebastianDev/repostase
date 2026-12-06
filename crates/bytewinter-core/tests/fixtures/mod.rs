use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Creates a real repository with `git init`, so detection is checked against
/// what git actually writes to disk.
pub fn git_repo(path: &Path) -> PathBuf {
    fs::create_dir_all(path).expect("create repo directory");
    let status = Command::new("git")
        .args(["init", "--quiet"])
        .arg(path)
        .status()
        .expect("run git");
    assert!(status.success(), "git init failed");
    path.to_path_buf()
}

/// Creates a directory whose `.git` is a file, the way linked worktrees and
/// submodules are laid out.
pub fn worktree_like(path: &Path) -> PathBuf {
    fs::create_dir_all(path).expect("create worktree directory");
    fs::write(path.join(".git"), "gitdir: ../elsewhere\n").expect("write .git file");
    path.to_path_buf()
}
