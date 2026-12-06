use std::fs;
use std::process::Command;

use tempfile::tempdir;

#[test]
fn scan_lists_repositories_and_fails_on_a_missing_root() {
    let root = tempdir().expect("tempdir");
    let repo = root.path().join("project");
    fs::create_dir_all(repo.join(".git")).expect("create repo");
    let bytewinter = env!("CARGO_BIN_EXE_bytewinter");

    let found = Command::new(bytewinter)
        .arg("scan")
        .arg(root.path())
        .output()
        .expect("run bytewinter");
    let missing = Command::new(bytewinter)
        .arg("scan")
        .arg(root.path().join("missing"))
        .output()
        .expect("run bytewinter");

    assert!(found.status.success());
    assert_eq!(
        String::from_utf8_lossy(&found.stdout).trim(),
        repo.display().to_string()
    );
    assert!(!missing.status.success());
}
