#![allow(dead_code)]

use std::fs::{self, File};
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, UNIX_EPOCH};

use walkdir::WalkDir;

/// A day, for building timestamps that read like the spec ("211 days ago").
pub const DAY: i64 = 24 * 60 * 60;

/// Creates a real repository with `git init`, so detection is checked against
/// what git actually writes to disk.
pub fn git_repo(path: &Path) -> PathBuf {
    fs::create_dir_all(path).expect("create repo directory");
    git(path, &["init", "--quiet"]);
    path.to_path_buf()
}

/// Creates a directory whose `.git` is a file, the way linked worktrees and
/// submodules are laid out.
pub fn worktree_like(path: &Path) -> PathBuf {
    fs::create_dir_all(path).expect("create worktree directory");
    fs::write(path.join(".git"), "gitdir: ../elsewhere\n").expect("write .git file");
    path.to_path_buf()
}

pub fn write_file(path: &Path, contents: &str) {
    fs::create_dir_all(path.parent().expect("parent")).expect("create parent");
    fs::write(path, contents).expect("write file");
}

/// Commits everything at `unix_time`, authored and committed on that date.
pub fn commit_all(repo: &Path, unix_time: i64) {
    let date = format!("{unix_time} +0000");
    git(repo, &["add", "-A"]);
    let status = Command::new("git")
        .current_dir(repo)
        .env("GIT_AUTHOR_DATE", &date)
        .env("GIT_COMMITTER_DATE", &date)
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.com",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(["commit", "--quiet", "--message", "work"])
        .status()
        .expect("run git commit");
    assert!(status.success(), "git commit failed");
}

pub fn git(repo: &Path, args: &[&str]) {
    let status = Command::new("git")
        .current_dir(repo)
        .args(args)
        .status()
        .expect("run git");
    assert!(status.success(), "git {args:?} failed");
}

pub fn set_mtime(path: &Path, unix_time: i64) {
    let file = fs::OpenOptions::new()
        .write(true)
        .open(path)
        .expect("open for mtime");
    file.set_modified(UNIX_EPOCH + Duration::from_secs(unix_time as u64))
        .expect("set mtime");
}

/// Sets every file below `path` (not `.git`) to `unix_time`.
pub fn age_files(path: &Path, unix_time: i64) {
    WalkDir::new(path)
        .into_iter()
        .filter_entry(|entry| entry.file_name() != ".git")
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file())
        .for_each(|entry| set_mtime(entry.path(), unix_time));
}

/// A Rust project whose last work, and whose `target/`, are `last_work` old.
/// `target/` is ignored and holds build output, like after `cargo build`.
pub fn rust_project(path: &Path, last_work: i64) -> PathBuf {
    let repo = git_repo(path);
    write_file(&repo.join("Cargo.toml"), "[package]\nname = \"demo\"\n");
    write_file(
        &repo.join("src/main.rs"),
        "fn main() {\n    println!(\"hi\");\n}\n",
    );
    write_file(&repo.join(".gitignore"), "target/\n");
    commit_all(&repo, last_work);

    write_file(&repo.join("target/debug/demo"), &"x".repeat(64 * 1024));
    age_files(&repo, last_work);
    repo
}

pub fn symlink_dir(target: &Path, link: &Path) {
    symlink(target, link).expect("create symlink");
}

pub fn file_len(path: &Path) -> u64 {
    File::open(path)
        .expect("open")
        .metadata()
        .expect("metadata")
        .len()
}
