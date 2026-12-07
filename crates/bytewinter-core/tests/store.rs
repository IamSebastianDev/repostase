mod fixtures;

use std::fs;

use bytewinter_core::scanner::scan_roots;
use bytewinter_core::store::{open_store, save_scan, scan_history};
use fixtures::{DAY, rust_project};
use tempfile::tempdir;

#[test]
fn every_scan_is_kept_as_a_snapshot_for_the_history() {
    let root = tempdir().expect("tempdir");
    let now = 1_800_000_000;
    rust_project(&root.path().join("one"), now - 200 * DAY);
    rust_project(&root.path().join("two"), now - 100 * DAY);
    let roots = [root.path().to_path_buf()];
    let mut store = open_store(&root.path().join("data/bytewinter.db")).expect("open store");

    let first = scan_roots(&roots).expect("scan");
    save_scan(&mut store, &first).expect("save");
    rust_project(&root.path().join("three"), now - 50 * DAY);
    let second = scan_roots(&roots).expect("scan");
    save_scan(&mut store, &second).expect("save");

    let history = scan_history(&store).expect("history");
    let repo_counts: Vec<_> = history.iter().map(|point| point.repos).collect();
    assert_eq!(repo_counts, [2, 3]);
    assert_eq!(history[1].regenerable_bytes, second.reclaimable_bytes());
    assert!(history[1].total_bytes > history[0].total_bytes);
}

#[test]
fn a_broken_repository_is_reported_without_sinking_the_scan() {
    let root = tempdir().expect("tempdir");
    let good = rust_project(&root.path().join("good"), 1_600_000_000);
    // An empty `.git` folder looks like a repository to the scanner, but git
    // refuses to work with it: a stand-in for a corrupted checkout.
    let broken = root.path().join("broken");
    fs::create_dir_all(broken.join(".git")).expect("fake repository");

    let report = scan_roots(&[root.path().to_path_buf()]).expect("scan");

    let scanned: Vec<_> = report.repos.iter().map(|repo| repo.path.clone()).collect();
    let failed: Vec<_> = report.failures.iter().map(|failure| failure.path.clone()).collect();
    assert_eq!(scanned, [good]);
    assert_eq!(failed, [broken]);
}

#[test]
fn an_unavailable_root_fails_the_scan() {
    let root = tempdir().expect("tempdir");

    assert!(scan_roots(&[root.path().join("Volumes/Missing")]).is_err());
}
