mod fixtures;

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use bytewinter_core::git::LocalWork;
use bytewinter_core::scanner::{RepoStats, scan_repo};
use bytewinter_core::sweep::{KeptReason, PlanConfig, SkipReason, plan_sweep};
use fixtures::shipped;
use fixtures::{DAY, age_files, commit_all, git, git_repo, pushed_clone, rust_project, set_mtime, stash};
use fixtures::{set_mode, symlink_dir, write_file};
use tempfile::tempdir;

// A fixed "now". Ages are written relative to it, so the results do not depend on
// the day the tests run.
const NOW: i64 = 1_800_000_000;

fn artifact_paths(stats: &RepoStats) -> Vec<PathBuf> {
    stats.artifacts.iter().map(|artifact| artifact.path.clone()).collect()
}

#[test]
fn finds_build_output_next_to_its_marker() {
    let root = tempdir().expect("tempdir");
    let repo = rust_project(&root.path().join("app"), NOW - 200 * DAY);
    write_file(&repo.join("web/package.json"), "{}\n");
    write_file(&repo.join(".gitignore"), "target/\nnode_modules/\n");
    write_file(&repo.join("web/node_modules/left-pad/index.js"), "module.exports = 1;\n");

    let stats = scan_repo(&repo, &shipped()).expect("scan");

    assert_eq!(artifact_paths(&stats), [PathBuf::from("target"), PathBuf::from("web/node_modules")]);
    let artifact_bytes: u64 = stats.artifacts.iter().map(|artifact| artifact.bytes).sum();
    assert_eq!(stats.sizes.regenerable, artifact_bytes);
    assert!(stats.sizes.regenerable >= 64 * 1024);
}

#[test]
fn leaves_directories_without_a_marker_alone() {
    let root = tempdir().expect("tempdir");
    let repo = git_repo(&root.path().join("notes"));
    write_file(&repo.join(".gitignore"), "target/\n");
    write_file(&repo.join("target/scratch.txt"), "not build output\n");
    commit_all(&repo, NOW - 200 * DAY);

    assert!(scan_repo(&repo, &shipped()).expect("scan").artifacts.is_empty());
}

#[test]
fn leaves_directories_git_does_not_ignore_alone() {
    let root = tempdir().expect("tempdir");
    let repo = rust_project(&root.path().join("app"), NOW - 200 * DAY);
    write_file(&repo.join(".gitignore"), "");

    assert!(scan_repo(&repo, &shipped()).expect("scan").artifacts.is_empty());
}

#[test]
fn leaves_directories_that_hold_tracked_files_alone() {
    let root = tempdir().expect("tempdir");
    let repo = rust_project(&root.path().join("app"), NOW - 200 * DAY);
    write_file(&repo.join("target/keep.txt"), "committed on purpose\n");
    git(&repo, &["add", "--force", "target/keep.txt"]);

    assert!(scan_repo(&repo, &shipped()).expect("scan").artifacts.is_empty());
}

#[test]
fn never_follows_a_symlinked_artifact_directory() {
    let root = tempdir().expect("tempdir");
    let repo = rust_project(&root.path().join("app"), NOW - 200 * DAY);
    let elsewhere = root.path().join("elsewhere");
    write_file(&elsewhere.join("precious.txt"), "outside the repository\n");
    std::fs::remove_dir_all(repo.join("target")).expect("remove target");
    symlink_dir(&elsewhere, &repo.join("target"));

    assert!(scan_repo(&repo, &shipped()).expect("scan").artifacts.is_empty());
}

#[test]
fn activity_is_the_later_of_the_commit_and_the_newest_tracked_file() {
    let root = tempdir().expect("tempdir");
    let committed = NOW - 200 * DAY;
    let repo = rust_project(&root.path().join("app"), committed);

    let at_rest = scan_repo(&repo, &shipped()).expect("scan");
    set_mtime(&repo.join("src/main.rs"), NOW - 3 * DAY);
    let edited = scan_repo(&repo, &shipped()).expect("scan");

    assert_eq!(at_rest.last_activity, Some(committed));
    assert_eq!(edited.last_commit, Some(committed));
    assert_eq!(edited.last_activity, Some(NOW - 3 * DAY));
}

#[test]
fn reports_history_and_local_only_work() {
    let root = tempdir().expect("tempdir");
    let repo = rust_project(&root.path().join("app"), NOW - 200 * DAY);
    write_file(&repo.join("scratch.txt"), "uncommitted\n");

    let stats = scan_repo(&repo, &shipped()).expect("scan");

    assert_eq!((stats.commits, stats.branches), (1, 1));
    assert_eq!(stats.uncommitted_files, 1);
    assert!(stats.unpushed, "a commit no remote has seen is unpushed");
}

#[test]
fn counts_code_without_build_output() {
    let root = tempdir().expect("tempdir");
    let repo = rust_project(&root.path().join("app"), NOW - 200 * DAY);
    write_file(&repo.join("target/debug/generated.rs"), "fn generated() {}\nfn more() {}\n");

    let stats = scan_repo(&repo, &shipped()).expect("scan");

    let rust = stats.languages.iter().find(|language| language.name == "Rust").expect("Rust");
    assert_eq!((rust.files, rust.lines), (1, 3));
    let language_lines: u64 = stats.languages.iter().map(|language| language.lines).sum();
    assert_eq!(stats.lines(), language_lines);
}

#[test]
fn plans_the_sweep_of_a_stale_repository_and_keeps_uncommitted_work() {
    let root = tempdir().expect("tempdir");
    let repo = rust_project(&root.path().join("old"), NOW - 200 * DAY);
    write_file(&repo.join("draft.txt"), "uncommitted\n");
    set_mtime(&repo.join("draft.txt"), NOW - 200 * DAY);
    let stats = scan_repo(&repo, &shipped()).expect("scan");

    let plan = plan_sweep(&[stats], &PlanConfig::default(), NOW);

    assert!(plan.skipped.is_empty());
    let [item] = plan.items.as_slice() else { panic!("one repository is planned") };
    assert_eq!(item.path, repo);
    assert_eq!(item.kept_uncommitted_files, 1);
    assert_eq!(plan.reclaimable_bytes(), item.bytes);
}

#[test]
fn skips_repositories_that_must_not_be_touched() {
    let root = tempdir().expect("tempdir");
    let active = rust_project(&root.path().join("active"), NOW - 5 * DAY);
    let pinned = rust_project(&root.path().join("pinned"), NOW - 200 * DAY);
    let building = rust_project(&root.path().join("building"), NOW - 200 * DAY);
    set_mtime(&building.join("target/debug/demo"), NOW - 60);
    let paths = [&active, &pinned, &building];
    let repos: Vec<_> = paths.iter().map(|path| scan_repo(path, &shipped()).expect("scan")).collect();
    let config = PlanConfig { pinned: HashSet::from([pinned.clone()]), ..PlanConfig::default() };

    let plan = plan_sweep(&repos, &config, NOW);

    assert!(plan.items.is_empty());
    let [recent] = plan.active.as_slice() else { panic!("one repository is active") };
    assert_eq!(recent.path, active);
    let reasons: Vec<_> = plan.skipped.iter().map(|skipped| (skipped.path.clone(), skipped.reason)).collect();
    assert_eq!(reasons.len(), 2);
    assert!(reasons.contains(&(pinned, SkipReason::Pinned)));
    assert!(reasons.contains(&(building, SkipReason::Building)));
}

#[test]
fn a_repository_without_artifacts_has_nothing_to_plan() {
    let root = tempdir().expect("tempdir");
    let repo = git_repo(&root.path().join("docs"));
    write_file(&repo.join("README.md"), "# docs\n");
    commit_all(&repo, NOW - 300 * DAY);
    age_files(&repo, NOW - 300 * DAY);

    let plan = plan_sweep(&[scan_repo(&repo, &shipped()).expect("scan")], &PlanConfig::default(), NOW);

    assert!(plan.items.is_empty() && plan.skipped.is_empty());
}

#[test]
fn a_repository_leaves_the_repositories_inside_it_to_themselves() {
    let root = tempdir().expect("tempdir");
    let parent = git_repo(&root.path().join("workspace"));
    write_file(&parent.join(".gitignore"), "child/\n");
    commit_all(&parent, NOW - 300 * DAY);
    let child = rust_project(&parent.join("child"), NOW - 200 * DAY);

    let parent_stats = scan_repo(&parent, &shipped()).expect("scan parent");
    let child_stats = scan_repo(&child, &shipped()).expect("scan child");

    assert!(parent_stats.artifacts.is_empty(), "the child's target/ belongs to the child");
    assert_eq!(
        parent_stats.sizes.total(),
        parent_stats.sizes.git + parent_stats.sizes.source + parent_stats.sizes.other
    );
    assert!(parent_stats.sizes.other < child_stats.sizes.total(), "the child's files are not the parent's");
    assert_eq!(parent_stats.files, 0);
    assert_eq!(artifact_paths(&child_stats), [PathBuf::from("target")]);
}

#[test]
fn a_repository_without_any_commit_counts_as_active() {
    let root = tempdir().expect("tempdir");
    let repo = git_repo(&root.path().join("fresh"));
    write_file(&repo.join("Cargo.toml"), "[package]\nname = \"fresh\"\n");
    write_file(&repo.join(".gitignore"), "target/\n");
    write_file(&repo.join("target/debug/fresh"), "build output\n");
    age_files(&repo, NOW - 400 * DAY);

    let plan = plan_sweep(&[scan_repo(&repo, &shipped()).expect("scan")], &PlanConfig::default(), NOW);

    assert!(plan.items.is_empty());
    assert_eq!(plan.active.len(), 1);
}

/// A stale project with a pushed clone inside its build output.
fn project_with_clone(root: &Path) -> (PathBuf, PathBuf) {
    let repo = rust_project(&root.join("app"), NOW - 200 * DAY);
    let clone = pushed_clone(root, &repo.join("target/dependency"));

    (repo, clone)
}

#[test]
fn removes_build_output_whose_repositories_can_be_cloned_again() {
    let root = tempdir().expect("tempdir");
    let (repo, clone) = project_with_clone(root.path());

    // On a branch, and detached the way package managers leave a dependency.
    let on_branch = scan_repo(&repo, &shipped()).expect("scan");
    git(&clone, &["checkout", "--quiet", "--detach"]);
    let detached = scan_repo(&repo, &shipped()).expect("scan");

    assert_eq!(artifact_paths(&on_branch), [PathBuf::from("target")]);
    assert_eq!(artifact_paths(&detached), [PathBuf::from("target")]);
}

#[test]
fn keeps_build_output_with_work_that_exists_only_there() {
    let uncommitted: fn(&Path) = |clone| write_file(&clone.join("patch.txt"), "local fix\n");
    let stashed: fn(&Path) = |clone| {
        write_file(&clone.join("lib.txt"), "local fix\n");
        stash(clone);
    };
    let unpushed: fn(&Path) = |clone| {
        write_file(&clone.join("lib.txt"), "local fix\n");
        commit_all(clone, NOW - 200 * DAY);
    };
    let detached: fn(&Path) = |clone| {
        git(clone, &["checkout", "--quiet", "--detach"]);
        write_file(&clone.join("lib.txt"), "local fix\n");
        commit_all(clone, NOW - 200 * DAY);
    };
    let broken: fn(&Path) = |clone| std::fs::remove_file(clone.join(".git/HEAD")).expect("break the clone");

    let cases = [
        (uncommitted, LocalWork::Uncommitted),
        (stashed, LocalWork::Stash),
        (unpushed, LocalWork::Unpushed),
        (detached, LocalWork::Unpushed),
        (broken, LocalWork::Unreadable),
    ];
    for (leave_work, expected) in cases {
        let root = tempdir().expect("tempdir");
        let (repo, clone) = project_with_clone(root.path());
        leave_work(&clone);

        let stats = scan_repo(&repo, &shipped()).expect("scan");

        assert!(stats.artifacts.is_empty(), "{expected:?} must keep target/");
        let repository = PathBuf::from("target/dependency");
        assert_eq!(stats.kept[0].reason, KeptReason::LocalWork { repository, work: expected });
    }
}

#[test]
fn the_plan_names_the_build_output_it_keeps() {
    let root = tempdir().expect("tempdir");
    let (repo, clone) = project_with_clone(root.path());
    write_file(&clone.join("patch.txt"), "local fix\n");

    // The clone's own files carry the real time, so "now" lies far beyond it.
    let plan = plan_sweep(&[scan_repo(&repo, &shipped()).expect("scan")], &PlanConfig::default(), 3_000_000_000);

    assert!(plan.items.is_empty());
    let [kept] = plan.kept.as_slice() else { panic!("one folder is kept") };
    assert_eq!((&kept.repo, &kept.artifact.path), (&repo, &PathBuf::from("target")));
}

#[test]
fn keeps_build_output_it_is_not_allowed_to_delete() {
    let root = tempdir().expect("tempdir");
    let repo = rust_project(&root.path().join("app"), NOW - 200 * DAY);
    let closed = repo.join("target/debug");
    set_mode(&closed, 0o555);

    let stats = scan_repo(&repo, &shipped()).expect("scan");
    // Opened again before asserting, so the temporary folder can be cleaned up.
    set_mode(&closed, 0o755);

    assert!(stats.artifacts.is_empty());
    assert_eq!(stats.kept[0].reason, KeptReason::NoPermission { path: closed });
}

#[test]
fn a_leftover_git_folder_is_not_answered_for_by_the_parent_repository() {
    let root = tempdir().expect("tempdir");
    let parent = git_repo(&root.path().join("workspace"));
    write_file(&parent.join("README.md"), "# workspace\n");
    commit_all(&parent, NOW - 300 * DAY);
    let leftover = parent.join("old-project");
    std::fs::create_dir_all(leftover.join(".git")).expect("leftover .git folder");

    assert!(scan_repo(&leftover, &shipped()).is_err());
}
