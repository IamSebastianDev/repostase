mod fixtures;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use bytewinter_core::job::{Job, Progress};
use bytewinter_core::scanner::{scan_repo, scan_roots};
use bytewinter_core::store::{Store, open_store, pending_manifest, sweep_log, swept_repos};
use bytewinter_core::sweep::{Plan, PlanConfig, RepoState, SweepRequest, execute_sweep, plan_sweep, repo_state};
use fixtures::shipped;
use fixtures::{DAY, age_files, chmod, pushed_clone, rust_project, set_mtime, symlink_dir, write_file};
use tempfile::{TempDir, tempdir};

// Far in the future, so that anything a test writes right now counts as old unless
// the test dates it otherwise. The results do not depend on the day they run.
const NOW: i64 = 3_000_000_000;

/// A stale project with a database next to it, outside the scanned folder.
fn stale_project() -> (TempDir, PathBuf, PathBuf, Store) {
    let sandbox = tempdir().expect("tempdir");
    let root = sandbox.path().join("repos");
    let repo = rust_project(&root.join("app"), NOW - 200 * DAY);
    let store = open_store(&sandbox.path().join("data/bytewinter.db")).expect("open store");

    (sandbox, root, repo, store)
}

fn review(root: &Path) -> Plan {
    let report = scan_roots(&[root.to_path_buf()], &shipped(), &Job::unattended()).expect("scan");

    plan_sweep(&report.repos, &PlanConfig::default(), NOW)
}

fn sweep(store: &Store, roots: &[PathBuf], plan: &Plan) -> bytewinter_core::sweep::SweepOutcome {
    let config = PlanConfig::default();
    let request = SweepRequest { roots, plan, config: &config, now: NOW, job: &Job::unattended() };

    execute_sweep(store, &request).expect("sweep")
}

#[test]
fn removes_the_build_output_and_nothing_else() {
    let (_sandbox, root, repo, store) = stale_project();
    write_file(&repo.join(".gitignore"), "target/\n.env\n");
    write_file(&repo.join(".env"), "SECRET=1\n");
    write_file(&repo.join("draft.txt"), "uncommitted\n");
    age_files(&repo, NOW - 200 * DAY);
    let plan = review(&root);

    let outcome = sweep(&store, &[root], &plan);

    assert!(!repo.join("target").exists());
    for kept in ["src/main.rs", "Cargo.toml", ".env", "draft.txt", ".git/HEAD"] {
        assert!(repo.join(kept).exists(), "{kept} must survive a sweep");
    }

    // Every removal is logged, and the repository can be rebuilt.
    assert_eq!(sweep_log(&store).expect("log"), outcome.removed);
    assert_eq!(outcome.removed.len(), 1);
    assert!(outcome.freed_bytes() > 0);
    let manifest = pending_manifest(&store, &repo).expect("read").expect("manifest");
    assert_eq!(manifest.artifacts[0].path, PathBuf::from("target"));
    assert_eq!(manifest.steps[0].args, ["build"]);
}

#[test]
fn leaves_build_output_that_gained_local_work_after_the_review() {
    let (sandbox, root, repo, store) = stale_project();
    let clone = pushed_clone(sandbox.path(), &repo.join("target/dependency"));
    let plan = review(&root);
    write_file(&clone.join("patch.txt"), "local fix\n");

    let outcome = sweep(&store, &[root], &plan);

    assert_eq!(plan.items.len(), 1, "the folder was up for removal when reviewed");
    assert!(clone.join("patch.txt").exists());
    assert!(outcome.removed.is_empty());
}

#[test]
fn leaves_a_repository_that_became_active_after_the_review() {
    let (_sandbox, root, repo, store) = stale_project();
    let plan = review(&root);
    set_mtime(&repo.join("src/main.rs"), NOW - DAY);

    let outcome = sweep(&store, &[root], &plan);

    assert!(repo.join("target").exists());
    assert!(outcome.removed.is_empty());
    assert!(outcome.refused[0].reason.contains("active"), "{}", outcome.refused[0].reason);
}

/// A project worked on yesterday.
fn active_project() -> (TempDir, PathBuf, PathBuf, Store) {
    let (sandbox, root, repo, store) = stale_project();
    set_mtime(&repo.join("src/main.rs"), NOW - DAY);

    (sandbox, root, repo, store)
}

#[test]
fn an_active_repository_is_swept_only_when_picked() {
    let (_sandbox, root, repo, store) = active_project();
    let mut plan = review(&root);

    let unpicked = sweep(&store, std::slice::from_ref(&root), &plan);
    let survived = repo.join("target").exists();
    plan.pick(std::slice::from_ref(&repo));
    let picked = sweep(&store, &[root], &plan);

    assert!(unpicked.removed.is_empty() && survived);
    assert_eq!(picked.removed.len(), 1);
    assert!(!repo.join("target").exists());
    assert!(repo.join("src/main.rs").exists());
}

#[test]
fn picking_does_not_override_a_running_build() {
    let (_sandbox, root, repo, store) = active_project();
    let mut plan = review(&root);
    plan.pick(std::slice::from_ref(&repo));
    set_mtime(&repo.join("target/debug/demo"), NOW - 60);

    let outcome = sweep(&store, &[root], &plan);

    assert!(repo.join("target").exists());
    assert!(outcome.removed.is_empty());
}

#[test]
fn removes_only_what_was_reviewed() {
    let (_sandbox, root, repo, store) = stale_project();
    write_file(&repo.join(".gitignore"), "target/\nnode_modules/\n");
    write_file(&repo.join("package.json"), "{}\n");
    age_files(&repo, NOW - 200 * DAY);
    let plan = review(&root);
    write_file(&repo.join("node_modules/late/index.js"), "installed after the review\n");
    age_files(&repo, NOW - 200 * DAY);

    sweep(&store, &[root], &plan);

    assert!(!repo.join("target").exists());
    assert!(repo.join("node_modules/late/index.js").exists());
}

#[test]
fn never_deletes_a_scan_root() {
    let (_sandbox, root, repo, store) = stale_project();
    let plan = review(&root);

    let outcome = sweep(&store, &[root, repo.join("target")], &plan);

    assert!(repo.join("target").exists());
    assert_eq!(outcome.refused.len(), 1);
}

#[test]
fn does_not_follow_symlinks_inside_build_output() {
    let (sandbox, root, repo, store) = stale_project();
    let elsewhere = sandbox.path().join("elsewhere");
    write_file(&elsewhere.join("precious.txt"), "outside the repository\n");
    symlink_dir(&elsewhere, &repo.join("target/shortcut"));
    let plan = review(&root);

    sweep(&store, &[root], &plan);

    assert!(!repo.join("target").exists());
    assert!(elsewhere.join("precious.txt").exists());
}

#[test]
fn a_swept_repository_says_so_until_its_build_output_is_back() {
    let (_sandbox, root, repo, store) = stale_project();
    let state = || {
        let stats = scan_repo(&repo, &shipped()).expect("scan");
        repo_state(&stats, &PlanConfig::default(), &swept_repos(&store).expect("read"), NOW)
    };

    let before = state();
    sweep(&store, std::slice::from_ref(&root), &review(&root));
    let swept = state();
    write_file(&repo.join("target/debug/demo"), "built by hand\n");
    let rebuilt = state();

    assert_eq!([before, swept], [RepoState::Stale, RepoState::Swept]);
    assert_ne!(rebuilt, RepoState::Swept);
}

#[test]
fn cancelling_stops_between_repositories() {
    let (_sandbox, root, repo, store) = stale_project();
    let second = rust_project(&root.join("tool"), NOW - 200 * DAY);
    let plan = review(&root);

    // Cancel as soon as the first repository is through.
    let cancel = AtomicBool::new(false);
    let stop = |_: Progress| cancel.store(true, Ordering::SeqCst);
    let job = Job { cancel: &cancel, on_progress: &stop };
    let config = PlanConfig::default();
    let request = SweepRequest { roots: &[root], plan: &plan, config: &config, now: NOW, job: &job };
    let outcome = execute_sweep(&store, &request).expect("sweep");

    assert_eq!(outcome.removed.len(), 1);
    let untouched = [repo, second].iter().filter(|path| path.join("target").exists()).count();
    assert_eq!(untouched, 1);
}

#[test]
fn a_removal_that_fails_halfway_reports_what_it_freed() {
    let (_sandbox, root, repo, store) = stale_project();
    let target = repo.join("target");
    let plan = review(&root);
    // An access list is not something the plan looks at, so this fails only once
    // the folder has been emptied.
    chmod(&target, &["+a", "everyone deny delete"]);

    let outcome = sweep(&store, &[root], &plan);
    chmod(&target, &["-N"]);

    assert!(target.exists() && !target.join("debug").exists());
    assert!(outcome.removed.is_empty());
    assert!(outcome.refused[0].freed > 0);
    assert_eq!(outcome.freed_bytes(), outcome.refused[0].freed);
    assert_eq!(sweep_log(&store).expect("log")[0].bytes, outcome.refused[0].freed);
}
