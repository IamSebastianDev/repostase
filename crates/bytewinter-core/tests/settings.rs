mod fixtures;

use std::path::{Path, PathBuf};

use bytewinter_core::job::Job;
use bytewinter_core::scanner::scan_roots;
use bytewinter_core::schedule::{is_due, next_run};
use bytewinter_core::store::{Settings, Store, load_settings, open_store, save_roots, save_scan};
use bytewinter_core::store::{save_settings, set_pinned};
use bytewinter_core::sweep::prepare_sweep;
use bytewinter_core::sweep::{CustomRule, PrepareRequest, Rules, SkipReason, SweepRequest, execute_sweep};
use fixtures::shipped;
use fixtures::{age_files, rust_project, write_file};
use tempfile::{TempDir, tempdir};

// Long ago for the real clock the planning reads.
const LAST_WORK: i64 = 1_600_000_000;

/// A stale project with a database next to it.
fn stale_project() -> (TempDir, PathBuf, PathBuf, PathBuf) {
    let sandbox = tempdir().expect("tempdir");
    let root = sandbox.path().canonicalize().expect("resolve").join("repos");
    let repo = rust_project(&root.join("app"), LAST_WORK);
    let database = sandbox.path().join("data/bytewinter.db");

    (sandbox, root, repo, database)
}

fn planned_and_skipped(root: &Path, database: &Path) -> (usize, Vec<SkipReason>) {
    let roots = [root.to_path_buf()];
    let job = Job::unattended();
    let request = PrepareRequest { roots: &roots, store_path: database, stale_after_days: None, job: &job };
    let plan = prepare_sweep(&request).expect("prepare").plan;

    (plan.items.len(), plan.skipped.iter().map(|skipped| skipped.reason).collect())
}

fn open(database: &Path) -> Store {
    open_store(database).expect("open store")
}

#[test]
fn a_pinned_repository_is_never_planned() {
    let (_sandbox, root, repo, database) = stale_project();

    set_pinned(&open(&database), &repo, true).expect("pin");
    let pinned = planned_and_skipped(&root, &database);
    set_pinned(&open(&database), &repo, false).expect("unpin");

    assert_eq!(pinned, (0, vec![SkipReason::Pinned]));
    assert_eq!(planned_and_skipped(&root, &database), (1, vec![]));
}

#[test]
fn pinning_after_the_review_still_protects_the_repository() {
    let (_sandbox, root, repo, database) = stale_project();
    let roots = [root];
    let job = Job::unattended();
    let request = PrepareRequest { roots: &roots, store_path: &database, stale_after_days: None, job: &job };
    let prepared = prepare_sweep(&request).expect("prepare");
    let store = open(&database);
    set_pinned(&store, &repo, true).expect("pin");

    // The app reads the configuration again when it carries a plan out.
    let config = bytewinter_core::sweep::load_plan_config(&store).expect("config");
    let request = SweepRequest { roots: &roots, plan: &prepared.plan, config: &config, now: prepared.now, job: &job };
    let outcome = execute_sweep(&store, &request).expect("sweep");

    assert!(outcome.removed.is_empty());
    assert!(repo.join("target").exists());
}

#[test]
fn the_chosen_threshold_decides_what_is_stale() {
    let (_sandbox, root, _repo, database) = stale_project();
    let store = open(&database);

    save_settings(&store, &Settings { stale_after_days: 100_000, ..Settings::default() }).expect("save");

    // Nothing is stale any more, and nothing is skipped: the repository is active.
    assert_eq!(planned_and_skipped(&root, &database), (0, vec![]));
}

#[test]
fn a_threshold_that_would_sweep_todays_work_is_refused() {
    let data = tempdir().expect("tempdir");
    let store = open(&data.path().join("bytewinter.db"));

    let saved = save_settings(&store, &Settings { stale_after_days: 0, ..Settings::default() });

    assert!(saved.is_err());
    assert_eq!(load_settings(&store).expect("load"), Settings::default());
}

#[test]
fn the_schedule_starts_with_the_first_scan_and_stops_when_paused() {
    let (_sandbox, root, _repo, database) = stale_project();
    let mut store = open(&database);
    let roots = [root];
    save_roots(&store, &roots).expect("roots");
    assert_eq!(next_run(&store).expect("next"), None);

    let report = scan_roots(&roots, &shipped(), &Job::unattended()).expect("scan");
    save_scan(&mut store, &report).expect("save");
    let due = report.scanned_at + 24 * 60 * 60;
    assert_eq!(next_run(&store).expect("next"), Some(due));
    assert!(!is_due(&store, None, due - 1).expect("early"));
    assert!(is_due(&store, None, due).expect("on time"));

    // A run that failed a minute ago is not tried again right away.
    assert!(!is_due(&store, Some(due), due + 60).expect("just tried"));
    assert!(is_due(&store, Some(due), due + 60 * 60).expect("rested"));

    save_settings(&store, &Settings { paused: true, ..Settings::default() }).expect("save");
    assert_eq!(next_run(&store).expect("next"), None);
}

/// The folders a sweep would remove with these rules, relative to the repository.
fn planned_folders(root: &Path, database: &Path, rules: Rules) -> Vec<PathBuf> {
    let store = open(database);
    save_settings(&store, &Settings { rules, ..Settings::default() }).expect("save");

    let roots = [root.to_path_buf()];
    let job = Job::unattended();
    let request = PrepareRequest { roots: &roots, store_path: database, stale_after_days: None, job: &job };
    let plan = prepare_sweep(&request).expect("prepare").plan;

    plan.items.iter().flat_map(|item| item.artifacts.iter().map(|artifact| artifact.path.clone())).collect()
}

#[test]
fn the_allowlist_follows_the_settings() {
    let (_sandbox, root, repo, database) = stale_project();
    write_file(&repo.join(".gitignore"), "target/\n_build/\n");
    write_file(&repo.join("mix.exs"), "");
    write_file(&repo.join("_build/app.beam"), "compiled");
    age_files(&repo, LAST_WORK);

    let custom = vec![CustomRule { directory: "_build".into(), marker: "mix.exs".into() }];
    let toggled = [("Rust".to_owned(), false)].into();

    assert_eq!(planned_folders(&root, &database, Rules::default()), [PathBuf::from("target")]);
    assert_eq!(planned_folders(&root, &database, Rules { toggled, custom }), [PathBuf::from("_build")]);
}

#[test]
fn a_rule_that_names_a_path_is_refused() {
    let sandbox = tempdir().expect("tempdir");
    let store = open(&sandbox.path().join("bytewinter.db"));

    for directory in ["", "..", ".git", "src/generated"] {
        let custom = vec![CustomRule { directory: directory.into(), marker: "Makefile".into() }];
        let settings = Settings { rules: Rules { custom, ..Rules::default() }, ..Settings::default() };

        assert!(save_settings(&store, &settings).is_err(), "{directory:?} was accepted");
    }
}
