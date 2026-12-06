mod fixtures;

use bytewinter_core::scanner::find_repos;
use fixtures::{git_repo, worktree_like};
use tempfile::tempdir;

#[test]
fn finds_repositories_at_any_depth() {
    let root = tempdir().expect("tempdir");
    let shallow = git_repo(&root.path().join("shallow"));
    let deep = git_repo(&root.path().join("clients/acme/shop"));

    let repos = find_repos(root.path()).expect("scan");

    assert_eq!(repos, vec![deep, shallow]);
}

#[test]
fn detects_worktrees_whose_git_entry_is_a_file() {
    let root = tempdir().expect("tempdir");
    let worktree = worktree_like(&root.path().join("feature-branch"));

    let repos = find_repos(root.path()).expect("scan");

    assert_eq!(repos, vec![worktree]);
}

#[test]
fn ignores_repositories_inside_build_output() {
    let root = tempdir().expect("tempdir");
    let app = git_repo(&root.path().join("app"));
    git_repo(&root.path().join("app/node_modules/vendored"));
    git_repo(&root.path().join("app/target/checkout"));

    let repos = find_repos(root.path()).expect("scan");

    assert_eq!(repos, vec![app]);
}

#[test]
fn reports_an_unavailable_root_instead_of_an_empty_result() {
    let root = tempdir().expect("tempdir");
    let unmounted = root.path().join("Volumes/Missing");

    let error = find_repos(&unmounted).expect_err("missing root");

    assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
}
