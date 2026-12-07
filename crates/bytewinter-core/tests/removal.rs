mod fixtures;

use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use bytewinter_core::job::Job;
use bytewinter_core::overview::load_overview;
use bytewinter_core::removal::{Loss, delete_repo, preview_removal};
use bytewinter_core::scanner::scan_roots;
use bytewinter_core::store::{Store, open_store, save_roots, save_scan, set_pinned, sweep_history};
use fixtures::{git_repo, pushed_clone, rust_project, shipped, stash, symlink_dir, write_file};
use tempfile::{TempDir, tempdir};

const NOW: i64 = 3_000_000_000;

/// A scan folder to put repositories into, and an empty database.
fn sandbox() -> (TempDir, PathBuf, Store) {
    let sandbox = tempdir().expect("tempdir");
    let root = sandbox.path().canonicalize().expect("resolve").join("repos");
    fs::create_dir_all(&root).expect("create root");
    let store = open_store(&sandbox.path().join("data/bytewinter.db")).expect("open store");

    (sandbox, root, store)
}

fn scanned(store: &mut Store, root: &Path) {
    let roots = [root.to_path_buf()];
    save_roots(store, &roots).expect("save roots");
    let report = scan_roots(&roots, &shipped(), &Job::unattended()).expect("scan");
    save_scan(store, &report).expect("save scan");
}

fn listed(store: &Store) -> Vec<PathBuf> {
    let overview = load_overview(store, NOW).expect("load").expect("scanned");

    overview.repos.into_iter().map(|repo| repo.stats.path).collect()
}

#[test]
fn a_deleted_repository_is_gone_and_logged_and_the_others_stay() {
    let (_sandbox, root, mut store) = sandbox();
    let doomed = rust_project(&root.join("doomed"), NOW);
    let other = rust_project(&root.join("doomed-not"), NOW);
    scanned(&mut store, &root);

    let preview = preview_removal(&store, &doomed).expect("preview");
    delete_repo(&mut store, &preview, NOW).expect("delete");

    assert!(!doomed.exists());
    assert!(other.join("src/main.rs").exists());
    assert_eq!(listed(&store), [other]);
    let history = sweep_history(&store).expect("history");
    assert_eq!((&history[0].folders[0].repo, history[0].folders[0].path.as_os_str().len()), (&doomed, 0));
}

#[test]
fn a_pushed_repository_without_local_files_loses_nothing() {
    let (sandbox, root, mut store) = sandbox();
    let repo = pushed_clone(sandbox.path(), &root.join("clone"));
    scanned(&mut store, &root);

    assert_eq!(preview_removal(&store, &repo).expect("preview").losses, []);
}

#[test]
fn work_that_exists_only_here_is_named() {
    let (sandbox, root, mut store) = sandbox();
    let repo = pushed_clone(sandbox.path(), &root.join("clone"));
    write_file(&repo.join("lib.txt"), "stashed\n");
    stash(&repo);
    write_file(&repo.join(".git/info/exclude"), ".env\n");
    write_file(&repo.join(".env"), "SECRET=1\n");
    write_file(&repo.join("notes.txt"), "untracked\n");
    scanned(&mut store, &root);

    let losses = preview_removal(&store, &repo).expect("preview").losses;

    let ignored = Loss::Ignored { paths: vec![".env".into()] };
    assert_eq!(losses, [Loss::Uncommitted { files: 1 }, ignored, Loss::Stashes { count: 1 }]);
}

#[test]
fn history_without_a_remote_is_named_and_build_output_is_not() {
    let (_sandbox, root, mut store) = sandbox();
    let repo = rust_project(&root.join("local"), NOW);
    scanned(&mut store, &root);

    assert_eq!(preview_removal(&store, &repo).expect("preview").losses, [Loss::NoRemote]);
}

#[test]
fn work_that_appeared_after_the_preview_is_not_deleted() {
    let (_sandbox, root, mut store) = sandbox();
    let repo = rust_project(&root.join("app"), NOW);
    scanned(&mut store, &root);
    let preview = preview_removal(&store, &repo).expect("preview");

    write_file(&repo.join("src/new.rs"), "fn added() {}\n");

    assert!(delete_repo(&mut store, &preview, NOW).is_err());
    assert!(repo.join("src/new.rs").exists());
}

#[test]
fn pinned_repositories_scan_folders_and_unscanned_paths_are_refused() {
    let (sandbox, root, mut store) = sandbox();
    git_repo(&root);
    let pinned = rust_project(&root.join("pinned"), NOW);
    let within_pinned = rust_project(&pinned.join("vendor/inner"), NOW);
    let outside = rust_project(&sandbox.path().join("elsewhere"), NOW);
    scanned(&mut store, &root);
    set_pinned(&store, &pinned, true).expect("pin");
    let later = rust_project(&root.join("later"), NOW);
    let link = root.join("link");
    symlink_dir(&outside, &link);

    for refused in [&root, &pinned, &within_pinned, &outside, &later, &link] {
        let preview = preview_removal(&store, refused).expect("preview");
        assert!(preview.blocked.is_some(), "{}", refused.display());
        assert!(delete_repo(&mut store, &preview, NOW).is_err());
        assert!(refused.exists(), "{}", refused.display());
    }
}

#[test]
fn nothing_is_deleted_if_part_of_the_repository_cannot_be() {
    let (_sandbox, root, mut store) = sandbox();
    let repo = rust_project(&root.join("app"), NOW);
    scanned(&mut store, &root);
    let closed = repo.join("target/debug");
    fs::set_permissions(&closed, Permissions::from_mode(0o555)).expect("close");

    let preview = preview_removal(&store, &repo).expect("preview");
    let result = delete_repo(&mut store, &preview, NOW);
    // Open it again so the sandbox can be cleaned up.
    fs::set_permissions(&closed, Permissions::from_mode(0o755)).expect("open");

    assert!(result.is_err());
    assert!(repo.join("src/main.rs").exists() && repo.join(".git").exists());
}

#[test]
fn deleting_a_repository_does_not_follow_its_symlinks() {
    let (sandbox, root, mut store) = sandbox();
    let repo = rust_project(&root.join("app"), NOW);
    let outside = sandbox.path().join("keep");
    write_file(&outside.join("important.txt"), "keep me\n");
    symlink_dir(&outside, &repo.join("shortcut"));
    scanned(&mut store, &root);

    let preview = preview_removal(&store, &repo).expect("preview");
    delete_repo(&mut store, &preview, NOW).expect("delete");

    assert!(!repo.exists());
    assert!(outside.join("important.txt").exists());
}
