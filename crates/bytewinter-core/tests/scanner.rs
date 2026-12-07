mod fixtures;

use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;

use bytewinter_core::scanner::find_repos;
use fixtures::{git_repo, worktree_like};
use tempfile::tempdir;

#[test]
fn finds_repositories_at_any_depth() {
    let root = tempdir().expect("tempdir");
    let shallow = git_repo(&root.path().join("shallow"));
    let deep = git_repo(&root.path().join("clients/acme/shop"));

    let repos = find_repos(root.path()).expect("scan").repos;

    assert_eq!(repos, vec![deep, shallow]);
}

#[test]
fn detects_worktrees_whose_git_entry_is_a_file() {
    let root = tempdir().expect("tempdir");
    let worktree = worktree_like(&root.path().join("feature-branch"));

    let repos = find_repos(root.path()).expect("scan").repos;

    assert_eq!(repos, vec![worktree]);
}

#[test]
fn ignores_repositories_inside_build_output() {
    let root = tempdir().expect("tempdir");
    let app = git_repo(&root.path().join("app"));
    git_repo(&root.path().join("app/node_modules/vendored"));
    git_repo(&root.path().join("app/target/checkout"));

    let repos = find_repos(root.path()).expect("scan").repos;

    assert_eq!(repos, vec![app]);
}

#[test]
fn reports_an_unavailable_root_instead_of_an_empty_result() {
    let root = tempdir().expect("tempdir");
    let unmounted = root.path().join("Volumes/Missing");

    let error = find_repos(&unmounted).err().expect("missing root");

    assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
}

#[test]
fn names_the_folders_it_may_not_read() {
    let root = tempdir().expect("tempdir");
    let app = git_repo(&root.path().join("app"));
    let locked = root.path().join("locked");
    fs::create_dir(&locked).expect("create");
    fs::set_permissions(&locked, Permissions::from_mode(0o000)).expect("lock");

    let found = find_repos(root.path()).expect("scan");

    fs::set_permissions(&locked, Permissions::from_mode(0o755)).expect("unlock");
    assert_eq!(found.repos, [app]);
    assert_eq!(found.unreadable, [locked]);
}
