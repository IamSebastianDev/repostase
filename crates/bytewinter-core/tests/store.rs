mod fixtures;

use std::fs;
use std::sync::atomic::{AtomicBool, Ordering};

use bytewinter_core::job::{Job, Progress};
use bytewinter_core::scanner::scan_roots;
use bytewinter_core::store::{load_roots, open_store, repo_detail, save_roots, save_scan, scan_history};
use fixtures::shipped;
use fixtures::{DAY, git_repo, rust_project, write_file};
use tempfile::tempdir;

#[test]
fn every_scan_is_kept_as_a_snapshot_for_the_history() {
    let root = tempdir().expect("tempdir");
    let now = 1_800_000_000;
    rust_project(&root.path().join("one"), now - 200 * DAY);
    rust_project(&root.path().join("two"), now - 100 * DAY);
    let roots = [root.path().to_path_buf()];
    let mut store = open_store(&root.path().join("data/bytewinter.db")).expect("open store");

    let first = scan_roots(&roots, &shipped(), &Job::unattended()).expect("scan");
    save_scan(&mut store, &first).expect("save");
    rust_project(&root.path().join("three"), now - 50 * DAY);
    let second = scan_roots(&roots, &shipped(), &Job::unattended()).expect("scan");
    save_scan(&mut store, &second).expect("save");

    let history = scan_history(&store, &roots).expect("history");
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

    let report = scan_roots(&[root.path().to_path_buf()], &shipped(), &Job::unattended()).expect("scan");

    let scanned: Vec<_> = report.repos.iter().map(|repo| repo.path.clone()).collect();
    let failed: Vec<_> = report.failures.iter().map(|failure| failure.path.clone()).collect();
    assert_eq!(scanned, [good]);
    assert_eq!(failed, [broken]);
}

#[test]
fn an_unavailable_root_fails_the_scan() {
    let root = tempdir().expect("tempdir");

    assert!(scan_roots(&[root.path().join("Volumes/Missing")], &shipped(), &Job::unattended()).is_err());
}

#[test]
fn a_cancelled_scan_reports_nothing_rather_than_part_of_the_drive() {
    let root = tempdir().expect("tempdir");
    for name in ["one", "two", "three"] {
        git_repo(&root.path().join(name));
    }

    // Cancel as soon as the first repository is through.
    let cancel = AtomicBool::new(false);
    let stop = |_: Progress| cancel.store(true, Ordering::SeqCst);
    let job = Job { cancel: &cancel, on_progress: &stop };

    assert!(scan_roots(&[root.path().to_path_buf()], &shipped(), &job).is_err());
}

#[test]
fn the_chosen_folders_are_remembered_until_others_are_chosen() {
    let data = tempdir().expect("tempdir");
    let path = data.path().join("bytewinter.db");
    let old = [data.path().join("old")];
    let new = [data.path().join("new")];

    let store = open_store(&path).expect("open store");
    save_roots(&store, &old).expect("save");
    save_roots(&store, &new).expect("save");
    drop(store);

    let reopened = open_store(&path).expect("open store");
    assert_eq!(load_roots(&reopened).expect("load"), new);
}

#[test]
fn the_details_of_a_repository_split_its_lines_by_kind() {
    let root = tempdir().expect("tempdir");
    let repo = rust_project(&root.path().join("app"), 1_600_000_000);
    write_file(&repo.join("src/lib.rs"), "// A comment.\n\npub fn one() {}\n");
    let roots = [root.path().to_path_buf()];
    let mut store = open_store(&root.path().join("data/bytewinter.db")).expect("open store");
    let report = scan_roots(&roots, &shipped(), &Job::unattended()).expect("scan");
    save_scan(&mut store, &report).expect("save");

    let detail = repo_detail(&store, &report.roots, &report.repos[0].path).expect("read").expect("detail");

    let rust = detail.languages.iter().find(|language| language.name == "Rust").expect("Rust");
    assert_eq!((rust.files, rust.comments, rust.blanks), (2, Some(1), Some(1)));
    assert_eq!((detail.commits, detail.uncommitted_files), (1, 1));
    assert_eq!(detail.artifacts[0].path, "target");
}

#[test]
fn a_database_from_before_comments_were_counted_still_takes_scans() {
    let root = tempdir().expect("tempdir");
    rust_project(&root.path().join("app"), 1_600_000_000);
    let roots = [root.path().to_path_buf()];
    let database = root.path().join("bytewinter.db");
    // The table as the first release created it.
    let old = "CREATE TABLE repo_languages (scan_id INTEGER NOT NULL, repo_id INTEGER NOT NULL,
        language TEXT NOT NULL, files INTEGER NOT NULL, lines INTEGER NOT NULL,
        PRIMARY KEY (scan_id, repo_id, language))";
    let status = std::process::Command::new("sqlite3").arg(&database).arg(old).status().expect("run sqlite3");
    assert!(status.success());

    let mut store = open_store(&database).expect("open store");
    let report = scan_roots(&roots, &shipped(), &Job::unattended()).expect("scan");

    save_scan(&mut store, &report).expect("save");
}
