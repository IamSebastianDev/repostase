mod fixtures;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use bytewinter_core::job::Job;
use bytewinter_core::rebuild::{RebuildRequest, RebuildStatus, RebuildStep, StepStatus};
use bytewinter_core::rebuild::{rebuild_repo, rebuild_steps, run_step};
use bytewinter_core::scanner::scan_repo;
use bytewinter_core::store::{Store, open_store, pending_manifest, restore_times};
use bytewinter_core::sweep::{ALLOWLIST, Artifact, PlanConfig, SkipReason, SweepRequest, execute_sweep, plan_sweep};
use fixtures::{DAY, rust_project, write_file};
use tempfile::{TempDir, tempdir};

const NOW: i64 = 3_000_000_000;

/// A Rust project that has just been swept.
fn swept_project() -> (TempDir, PathBuf, Store) {
    let sandbox = tempdir().expect("tempdir");
    let repo = rust_project(&sandbox.path().join("repos/app"), NOW - 200 * DAY);
    let store = open_store(&sandbox.path().join("data/bytewinter.db")).expect("open store");
    let config = PlanConfig::default();
    let plan = plan_sweep(&[scan_repo(&repo).expect("scan")], &config, NOW);

    let roots = [sandbox.path().join("repos")];
    let job = Job::unattended();
    let request = SweepRequest { roots: &roots, plan: &plan, config: &config, now: NOW, job: &job };
    execute_sweep(&store, &request).expect("sweep");
    assert!(!repo.join("target").exists());

    (sandbox, repo, store)
}

fn restore(store: &Store, repo: &Path) -> anyhow::Result<RebuildStatus> {
    let cancel = AtomicBool::new(false);

    rebuild_repo(store, &RebuildRequest { repo, cancel: &cancel, now: NOW }, &mut |_| {})
}

fn artifact(path: &str, ecosystem: &'static str) -> Artifact {
    Artifact { path: path.into(), ecosystem, bytes: 0, newest_mtime: None }
}

#[test]
fn restore_rebuilds_the_project_and_keeps_it_from_being_swept_right_again() {
    let (_sandbox, repo, store) = swept_project();

    let status = restore(&store, &repo).expect("restore");

    assert_eq!(status, RebuildStatus::Restored);
    assert!(repo.join("target/debug/demo").exists());
    assert_eq!(pending_manifest(&store, &repo).expect("read"), None);

    // No tracked file changed, yet the next day's sweep leaves the restore alone.
    let restored_at = restore_times(&store).expect("times");
    let config = PlanConfig { restored_at, ..PlanConfig::default() };
    let plan = plan_sweep(&[scan_repo(&repo).expect("scan")], &config, NOW + DAY);
    let reasons: Vec<_> = plan.skipped.iter().map(|skipped| skipped.reason).collect();
    assert_eq!(reasons, [SkipReason::Active]);
}

#[test]
fn a_failed_restore_can_be_tried_again() {
    let (_sandbox, repo, store) = swept_project();
    write_file(&repo.join("src/main.rs"), "this does not compile\n");

    assert!(restore(&store, &repo).is_err());
    assert!(pending_manifest(&store, &repo).expect("read").is_some());
}

#[test]
fn cancelling_stops_a_running_command() {
    let folder = tempdir().expect("tempdir");
    let step = RebuildStep::new(Path::new(""), "sh", &["-c", "echo started; sleep 600; echo finished"]);
    let cancel = AtomicBool::new(false);
    let mut output = Vec::new();

    // Cancel as soon as the command reports that it is running.
    let status = run_step(folder.path(), &step, &cancel, &mut |line| {
        output.push(line.to_owned());
        cancel.store(true, Ordering::SeqCst);
    });

    assert_eq!(status.expect("run"), StepStatus::Cancelled);
    assert_eq!(output, ["started"]);
}

#[test]
fn restore_installs_with_the_package_manager_the_project_uses() {
    let repo = tempdir().expect("tempdir");
    write_file(&repo.path().join("pnpm-lock.yaml"), "");
    let artifacts = [artifact("node_modules", "Node"), artifact("packages/web/node_modules", "Node")];

    let steps = rebuild_steps(repo.path(), &artifacts, &ALLOWLIST);

    // One install at the workspace root covers both folders.
    let install = RebuildStep::new(Path::new(""), "pnpm", &["install", "--frozen-lockfile"]);
    assert_eq!(steps, [install]);
}

#[test]
fn restore_builds_the_cargo_profiles_that_were_there() {
    let repo = tempdir().expect("tempdir");
    write_file(&repo.path().join("target/release/demo"), "");

    let steps = rebuild_steps(repo.path(), &[artifact("target", "Rust")], &ALLOWLIST);

    assert_eq!(steps, [RebuildStep::new(Path::new(""), "cargo", &["build", "--release"])]);
}
