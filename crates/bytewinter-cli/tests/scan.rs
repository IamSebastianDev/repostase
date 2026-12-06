use std::fs::{self, OpenOptions};
use std::path::Path;
use std::process::{Command, Output};
use std::time::{Duration, UNIX_EPOCH};

use bytewinter_core::store::{open_store, scan_history};
use tempfile::tempdir;

const LONG_AGO: u64 = 1_577_836_800; // 2020-01-01

fn git(repo: &Path, envs: &[(&str, &str)], args: &[&str]) {
    let status = Command::new("git")
        .current_dir(repo)
        .envs(envs.iter().copied())
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.com",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .status()
        .expect("run git");
    assert!(status.success(), "git {args:?} failed");
}

/// A Rust project last touched in 2020, with build output in `target/`.
fn stale_rust_project(path: &Path) {
    let date = format!("{LONG_AGO} +0000");
    let dated = [
        ("GIT_AUTHOR_DATE", date.as_str()),
        ("GIT_COMMITTER_DATE", date.as_str()),
    ];
    fs::create_dir_all(path.join("src")).expect("create project");
    git(path, &[], &["init", "--quiet"]);
    fs::write(path.join("Cargo.toml"), "[package]\nname = \"demo\"\n").expect("write");
    fs::write(path.join("src/main.rs"), "fn main() {}\n").expect("write");
    fs::write(path.join(".gitignore"), "target/\n").expect("write");
    git(path, &dated, &["add", "-A"]);
    git(path, &dated, &["commit", "--quiet", "--message", "work"]);

    fs::create_dir_all(path.join("target/debug")).expect("create target");
    fs::write(path.join("target/debug/demo"), vec![0u8; 128 * 1024]).expect("write");
    for file in [
        "Cargo.toml",
        "src/main.rs",
        ".gitignore",
        "target/debug/demo",
    ] {
        let handle = OpenOptions::new()
            .write(true)
            .open(path.join(file))
            .expect("open");
        handle
            .set_modified(UNIX_EPOCH + Duration::from_secs(LONG_AGO))
            .expect("set mtime");
    }
}

fn bytewinter(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_bytewinter"))
        .args(args)
        .output()
        .expect("run bytewinter")
}

#[test]
fn scan_stores_a_snapshot_and_reports_what_can_be_reclaimed() {
    let root = tempdir().expect("tempdir");
    stale_rust_project(&root.path().join("demo"));
    let db = root.path().join("data/bytewinter.db");

    let output = bytewinter(&[
        "scan",
        "--db",
        db.to_str().expect("utf8"),
        root.path().to_str().expect("utf8"),
    ]);

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Scanned 1 repositories"), "{stdout}");
    let history = scan_history(&open_store(&db).expect("open store")).expect("history");
    assert_eq!(history.len(), 1);
    assert!(history[0].regenerable_bytes >= 128 * 1024);
}

#[test]
fn plan_lists_the_folders_a_sweep_would_remove_and_deletes_nothing() {
    let root = tempdir().expect("tempdir");
    stale_rust_project(&root.path().join("demo"));

    let output = bytewinter(&["plan", root.path().to_str().expect("utf8")]);

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("in 1 repositories") && stdout.contains("target/"),
        "{stdout}"
    );
    assert!(root.path().join("demo/target/debug/demo").exists());
}

#[test]
fn an_unavailable_root_is_an_error() {
    let root = tempdir().expect("tempdir");

    let output = bytewinter(&[
        "plan",
        root.path().join("Volumes/Missing").to_str().expect("utf8"),
    ]);

    assert!(!output.status.success());
}
