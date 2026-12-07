// Each test file is compiled on its own and uses only some of these helpers, so
// the "unused" warning would be noise.
#![allow(dead_code)]

use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, UNIX_EPOCH};

use bytewinter_core::sweep::{Ecosystem, Rules, allowlist};
use walkdir::WalkDir;

/// One day in seconds.
pub const DAY: i64 = 24 * 60 * 60;

/// The allowlist as it ships.
pub fn shipped() -> Vec<Ecosystem> {
    allowlist(&Rules::default())
}

/// Creates an empty git repository.
pub fn git_repo(path: &Path) -> PathBuf {
    // A real `git init`, so detection is checked against what git writes to disk.
    fs::create_dir_all(path).expect("create repo directory");
    git(path, &["init", "--quiet"]);
    path.to_path_buf()
}

/// Creates a directory whose `.git` is a file.
pub fn worktree_like(path: &Path) -> PathBuf {
    // This is how linked worktrees and submodules are laid out.
    fs::create_dir_all(path).expect("create worktree directory");
    fs::write(path.join(".git"), "gitdir: ../elsewhere\n").expect("write .git file");
    path.to_path_buf()
}

pub fn write_file(path: &Path, contents: &str) {
    fs::create_dir_all(path.parent().expect("parent")).expect("create parent");
    fs::write(path, contents).expect("write file");
}

// A fixed identity and no signing, so commits work on a machine (or CI runner)
// with any git configuration, or none.
const IDENTITY: [&str; 6] = ["-c", "user.name=Test", "-c", "user.email=test@example.com", "-c", "commit.gpgsign=false"];

/// Commits everything, authored and committed at `unix_time`.
pub fn commit_all(repo: &Path, unix_time: i64) {
    let date = format!("{unix_time} +0000");
    git(repo, &["add", "-A"]);
    let mut command = Command::new("git");
    command.current_dir(repo).env("GIT_AUTHOR_DATE", &date).env("GIT_COMMITTER_DATE", &date);
    command.args(IDENTITY).args(["commit", "--quiet", "--message", "work"]);

    let status = command.status().expect("run git commit");
    assert!(status.success(), "git commit failed");
}

pub fn git(repo: &Path, args: &[&str]) {
    let mut command = Command::new("git");
    command.current_dir(repo).args(args);

    let status = command.status().expect("run git");
    assert!(status.success(), "git {args:?} failed");
}

/// Clones a one-commit upstream, created next to `root`, into `destination`.
pub fn pushed_clone(root: &Path, destination: &Path) -> PathBuf {
    // A real remote, so git has remote branches to compare against.
    let upstream = git_repo(&root.join("upstream"));
    write_file(&upstream.join("lib.txt"), "published\n");
    commit_all(&upstream, 1_000_000_000);

    let (from, to) = (upstream.to_str().expect("utf-8"), destination.to_str().expect("utf-8"));
    git(root, &["clone", "--quiet", from, to]);
    destination.to_path_buf()
}

/// Stashes the changes of a repository.
pub fn stash(repo: &Path) {
    let mut args = IDENTITY.to_vec();
    args.extend(["stash", "--quiet"]);
    git(repo, &args);
}

pub fn set_mtime(path: &Path, unix_time: i64) {
    let file = fs::OpenOptions::new().write(true).open(path).expect("open for mtime");
    let time = UNIX_EPOCH + Duration::from_secs(unix_time as u64);

    file.set_modified(time).expect("set mtime");
}

/// Sets every file below `path` (not `.git`) to `unix_time`.
pub fn age_files(path: &Path, unix_time: i64) {
    let walk = WalkDir::new(path).into_iter().filter_entry(|entry| entry.file_name() != ".git");
    let files = walk.filter_map(Result::ok).filter(|entry| entry.file_type().is_file());

    for file in files {
        set_mtime(file.path(), unix_time);
    }
}

/// Creates a Rust project last worked on at `last_work`, with an ignored `target/`.
pub fn rust_project(path: &Path, last_work: i64) -> PathBuf {
    let repo = git_repo(path);
    write_file(&repo.join("Cargo.toml"), "[package]\nname = \"demo\"\n");
    write_file(&repo.join("src/main.rs"), "fn main() {\n    println!(\"hi\");\n}\n");
    write_file(&repo.join(".gitignore"), "target/\n");
    commit_all(&repo, last_work);

    // The build output comes after the commit, like after a real `cargo build`, and
    // everything is aged so that nothing looks freshly touched.
    write_file(&repo.join("target/debug/demo"), &"x".repeat(64 * 1024));
    age_files(&repo, last_work);
    repo
}

pub fn symlink_dir(target: &Path, link: &Path) {
    symlink(target, link).expect("create symlink");
}

/// Sets the permissions of a file or folder.
pub fn set_mode(path: &Path, mode: u32) {
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("set permissions");
}

/// Changes the access list of a path, as `chmod` takes it.
pub fn chmod(path: &Path, args: &[&str]) {
    let status = Command::new("chmod").args(args).arg(path).status().expect("run chmod");
    assert!(status.success(), "chmod {args:?}");
}
