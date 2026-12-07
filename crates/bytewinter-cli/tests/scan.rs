use std::fs::{self, OpenOptions};
use std::path::Path;
use std::process::{Command, Output};
use std::time::{Duration, UNIX_EPOCH};

use bytewinter_core::store::{open_store, scan_history};
use tempfile::tempdir;

// These tests run the real binary, the way a user would. Only that proves the
// arguments, the exit codes and the printed report work together.

const LONG_AGO: u64 = 1_577_836_800; // 2020-01-01

// A fixed identity and no signing, so commits work on a machine (or CI runner)
// with any git configuration, or none.
const IDENTITY: [&str; 6] = ["-c", "user.name=Test", "-c", "user.email=test@example.com", "-c", "commit.gpgsign=false"];

fn git(repo: &Path, envs: &[(&str, &str)], args: &[&str]) {
    let mut command = Command::new("git");
    command.current_dir(repo).envs(envs.iter().copied()).args(IDENTITY).args(args);

    let status = command.status().expect("run git");
    assert!(status.success(), "git {args:?} failed");
}

/// Creates a Rust project last touched in 2020, with build output in `target/`.
fn stale_rust_project(path: &Path) {
    let date = format!("{LONG_AGO} +0000");
    let dated = [("GIT_AUTHOR_DATE", date.as_str()), ("GIT_COMMITTER_DATE", date.as_str())];
    fs::create_dir_all(path.join("src")).expect("create project");
    git(path, &[], &["init", "--quiet"]);
    fs::write(path.join("Cargo.toml"), "[package]\nname = \"demo\"\n").expect("write");
    fs::write(path.join("src/main.rs"), "fn main() {}\n").expect("write");
    fs::write(path.join(".gitignore"), "target/\n").expect("write");
    git(path, &dated, &["add", "-A"]);
    git(path, &dated, &["commit", "--quiet", "--message", "work"]);

    fs::create_dir_all(path.join("target/debug")).expect("create target");
    fs::write(path.join("target/debug/demo"), vec![0u8; 128 * 1024]).expect("write");
    // Committing in the past is not enough: activity also looks at file mtimes.
    for file in ["Cargo.toml", "src/main.rs", ".gitignore", "target/debug/demo"] {
        set_long_ago(&path.join(file));
    }
}

fn set_long_ago(file: &Path) {
    let handle = OpenOptions::new().write(true).open(file).expect("open");
    let then = UNIX_EPOCH + Duration::from_secs(LONG_AGO);

    handle.set_modified(then).expect("set mtime");
}

fn text(path: &Path) -> &str {
    path.to_str().expect("utf8 path")
}

fn bytewinter(args: &[&str]) -> Output {
    // Cargo builds the binary before the tests and tells us where it is.
    let mut command = Command::new(env!("CARGO_BIN_EXE_bytewinter"));

    command.args(args).output().expect("run bytewinter")
}

#[test]
fn scan_stores_a_snapshot_and_reports_what_can_be_reclaimed() {
    let root = tempdir().expect("tempdir");
    stale_rust_project(&root.path().join("demo"));
    let db = root.path().join("data/bytewinter.db");

    let output = bytewinter(&["scan", "--db", text(&db), text(root.path())]);

    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Scanned 1 repositories"), "{stdout}");
    // Snapshots record the roots as resolved paths.
    let roots = [root.path().canonicalize().expect("resolve")];
    let history = scan_history(&open_store(&db).expect("open store"), &roots).expect("history");
    assert_eq!(history.len(), 1);
    assert!(history[0].regenerable_bytes >= 128 * 1024);
}

#[test]
fn plan_lists_the_folders_a_sweep_would_remove_and_deletes_nothing() {
    let root = tempdir().expect("tempdir");
    stale_rust_project(&root.path().join("demo"));

    let db = root.path().join("data/bytewinter.db");

    let output = bytewinter(&["plan", "--db", text(&db), text(root.path())]);

    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("in 1 repositories") && stdout.contains("target/"), "{stdout}");
    // The dry run's promise, checked on disk.
    assert!(root.path().join("demo/target/debug/demo").exists());
}

#[test]
fn an_unavailable_root_is_an_error() {
    let root = tempdir().expect("tempdir");

    let missing = root.path().join("Volumes/Missing");

    let output = bytewinter(&["plan", text(&missing)]);

    assert!(!output.status.success());
}

#[test]
fn sweep_deletes_only_when_confirmed() {
    let root = tempdir().expect("tempdir");
    stale_rust_project(&root.path().join("demo"));
    let db = root.path().join("data/bytewinter.db");
    let output_file = root.path().join("demo/target/debug/demo");

    let dry_run = bytewinter(&["sweep", "--db", text(&db), text(root.path())]);
    let kept = output_file.exists();
    let confirmed = bytewinter(&["sweep", "--yes", "--db", text(&db), text(root.path())]);

    assert!(dry_run.status.success() && kept, "a sweep without --yes deletes nothing");
    assert!(confirmed.status.success(), "{}", String::from_utf8_lossy(&confirmed.stderr));
    assert!(!root.path().join("demo/target").exists());
    assert!(root.path().join("demo/src/main.rs").exists());
}

#[test]
fn inherited_git_variables_do_not_redirect_the_answers() {
    let root = tempdir().expect("tempdir");
    stale_rust_project(&root.path().join("demo"));
    let db = root.path().join("data/bytewinter.db");

    // As if started from a git hook of some other repository.
    let mut command = Command::new(env!("CARGO_BIN_EXE_bytewinter"));
    command.args(["plan", "--db", text(&db), text(root.path())]).env("GIT_DIR", root.path().join("elsewhere"));
    let output = command.output().expect("run bytewinter");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("in 1 repositories"), "{stdout}{}", String::from_utf8_lossy(&output.stderr));
}
