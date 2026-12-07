mod fixtures;

use std::path::{Path, PathBuf};

use bytewinter_core::job::Job;
use bytewinter_core::overview::{Overview, load_overview, refresh_overview};
use bytewinter_core::scanner::scan_roots;
use bytewinter_core::store::{Store, open_store, save_roots, save_scan};
use bytewinter_core::sweep::{PlanConfig, RepoState, SweepRequest, execute_sweep, plan_sweep};
use fixtures::shipped;
use fixtures::{DAY, rust_project};
use tempfile::tempdir;

// Far in the future, so that what a test writes right now counts as old.
const NOW: i64 = 3_000_000_000;

fn chosen_and_scanned(store: &mut Store, root: &Path) {
    let roots = [root.to_path_buf()];
    save_roots(store, &roots).expect("save roots");
    let report = scan_roots(&roots, &shipped(), &Job::unattended()).expect("scan");
    save_scan(store, &report).expect("save scan");
}

/// Returns name, state and build output size of every repository, by name.
fn rows(overview: &Overview) -> Vec<(String, RepoState, bool)> {
    let row = |repo: &bytewinter_core::overview::OverviewRepo| {
        let name = repo.stats.path.file_name().expect("name").to_string_lossy().into_owned();
        (name, repo.state, repo.stats.sizes.regenerable > 0)
    };
    let mut rows: Vec<_> = overview.repos.iter().map(row).collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    rows
}

#[test]
fn the_dashboard_follows_what_a_sweep_changed() {
    let sandbox = tempdir().expect("tempdir");
    let root = sandbox.path().join("repos");
    let old = rust_project(&root.join("old"), NOW - 200 * DAY);
    rust_project(&root.join("new"), NOW - DAY);
    let mut store = open_store(&sandbox.path().join("data/bytewinter.db")).expect("open store");
    chosen_and_scanned(&mut store, &root);

    let before = load_overview(&store, NOW).expect("load").expect("scanned");
    let report = scan_roots(std::slice::from_ref(&root), &shipped(), &Job::unattended()).expect("scan");
    let plan = plan_sweep(&report.repos, &PlanConfig::default(), NOW);
    let roots: [PathBuf; 1] = [root.clone()];
    let config = PlanConfig::default();
    let request = SweepRequest { roots: &roots, plan: &plan, config: &config, now: NOW, job: &Job::unattended() };
    execute_sweep(&store, &request).expect("sweep");
    refresh_overview(&mut store, &roots, std::slice::from_ref(&old), NOW).expect("refresh");
    let after = load_overview(&store, NOW).expect("load").expect("scanned");

    let new = ("new".to_owned(), RepoState::Active, true);
    assert_eq!(rows(&before), [new.clone(), ("old".to_owned(), RepoState::Stale, true)]);
    assert_eq!(rows(&after), [new, ("old".to_owned(), RepoState::Swept, false)]);
    assert!(!after.languages.is_empty());

    // What the sweep freed is counted, and the kinds of build output are named.
    assert_eq!(before.reclaimed_bytes, 0);
    assert!(after.reclaimed_bytes > 0);
    assert_eq!(after.sweeps.iter().map(|sweep| sweep.bytes).sum::<u64>(), after.reclaimed_bytes);
    let removed: Vec<_> = after.sweeps[0].folders.iter().map(|folder| (&folder.repo, folder.path.as_path())).collect();
    assert_eq!(removed, [(&old, Path::new("target"))]);
    // The refresh is dated `NOW`, a different day than the scan.
    assert_eq!(after.history.len(), 2);
    assert!(after.history[1].total_bytes < after.history[0].total_bytes);
    let kinds: Vec<_> = before.repos.iter().map(|repo| repo.stats.ecosystems.join(",")).collect();
    assert_eq!(kinds, ["Rust", "Rust"]);
}

#[test]
fn a_scan_of_other_folders_does_not_take_over_the_dashboard() {
    let sandbox = tempdir().expect("tempdir");
    let (mine, other) = (sandbox.path().join("mine"), sandbox.path().join("other"));
    rust_project(&mine.join("app"), NOW - DAY);
    rust_project(&other.join("one"), NOW - DAY);
    rust_project(&other.join("two"), NOW - DAY);
    let mut store = open_store(&sandbox.path().join("data/bytewinter.db")).expect("open store");
    chosen_and_scanned(&mut store, &mine);

    // The command line shares the database and can scan anything.
    let report = scan_roots(std::slice::from_ref(&other), &shipped(), &Job::unattended()).expect("scan");
    save_scan(&mut store, &report).expect("save scan");

    let overview = load_overview(&store, NOW).expect("load").expect("scanned");
    assert_eq!(overview.repos.len(), 1);
}
