mod fixtures;

use std::path::PathBuf;

use bytewinter_core::job::Job;
use bytewinter_core::sweep::{PrepareRequest, prepare_repo_sweep};
use fixtures::rust_project;
use tempfile::tempdir;

// Long ago for the real clock the planning reads.
const LAST_WORK: i64 = 1_600_000_000;

#[test]
fn sweeping_one_repository_plans_nothing_else() {
    let sandbox = tempdir().expect("tempdir");
    let roots = [sandbox.path().canonicalize().expect("resolve").join("repos")];
    let chosen = rust_project(&roots[0].join("chosen"), LAST_WORK);
    rust_project(&roots[0].join("other"), LAST_WORK);
    rust_project(&chosen.join("vendor/inner"), LAST_WORK);
    let store_path = sandbox.path().join("data/bytewinter.db");
    let job = Job::unattended();
    let request = PrepareRequest { roots: &roots, store_path: &store_path, stale_after_days: None, job: &job };

    let prepared = prepare_repo_sweep(&request, &chosen).expect("prepare");

    let planned: Vec<PathBuf> = prepared.plan.items.into_iter().map(|item| item.path).collect();
    assert_eq!(planned, [chosen]);
    assert_eq!(prepared.roots, roots);
}

#[test]
fn a_repository_outside_the_chosen_folders_is_refused() {
    let sandbox = tempdir().expect("tempdir");
    let roots = [sandbox.path().join("repos")];
    rust_project(&roots[0].join("mine"), LAST_WORK);
    let outside = rust_project(&sandbox.path().join("elsewhere"), LAST_WORK);
    let store_path = sandbox.path().join("data/bytewinter.db");
    let job = Job::unattended();
    let request = PrepareRequest { roots: &roots, store_path: &store_path, stale_after_days: None, job: &job };

    assert!(prepare_repo_sweep(&request, &outside).is_err());
}
