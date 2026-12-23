// codechi:test zit

use crate::test_repo::{add_worktree, git, init_repo, TempDir};
use ccvcslib::{CallControl, CancelHandle, GitVcs, Stop, Vcs, VcsError, VcsReads};
use std::fs;
use std::path::Path;
use std::time::Duration;

#[test]
fn sparse_watch_paths_full_copy() {
    let tmp = TempDir::new("sparse-watch-full");
    let repo = init_repo(&tmp.join("repo"));
    let dot = repo.join(".git");
    assert!(!dot.join("info/sparse-checkout").exists());
    assert_eq!(Vcs::sparse_watch_paths(&GitVcs::default(), &repo).unwrap(), vec![
        dot.join("info"), dot.join("index"), dot.join("config"),
    ]);

    git(&repo, &["sparse-checkout", "set", "a"]);
    assert!(dot.join("info/sparse-checkout").exists());
    assert_eq!(VcsReads::sparse_watch_paths(&GitVcs::default(), &repo).unwrap(), vec![
        dot.join("info/sparse-checkout"), dot.join("index"), dot.join("config"), dot.join("config.worktree"),
    ]);
}

#[test]
fn sparse_watch_paths_linked_worktree() {
    let tmp = TempDir::new("sparse-watch-linked");
    let main = init_repo(&tmp.join("main"));
    let linked = tmp.join("linked");
    add_worktree(&main, &linked);
    let pointer = fs::read_to_string(linked.join(".git")).unwrap();
    let own = linked.join(pointer.trim().strip_prefix("gitdir: ").unwrap());
    let common = main.join(".git");
    assert_eq!(Vcs::sparse_watch_paths(&GitVcs::default(), &linked).unwrap(), vec![
        own.clone(), own.join("index"), common.join("config"),
    ]);

    git(&linked, &["sparse-checkout", "set", "b"]);
    assert!(!common.join("config.worktree").exists());
    assert_eq!(Vcs::sparse_watch_paths(&GitVcs::default(), &linked).unwrap(), vec![
        own.join("info/sparse-checkout"), own.join("index"), common.join("config"), own.join("config.worktree"),
    ]);
}

#[test]
fn sparse_watch_paths_change_with_the_set() {
    let tmp = TempDir::new("sparse-watch-changes");
    let repo = init_repo(&tmp.join("repo"));
    let snapshot = |path: &Path| -> Vec<u8> {
        if path.is_dir() {
            let mut names: Vec<_> = fs::read_dir(path).unwrap().map(|entry| entry.unwrap().file_name()).collect();
            names.sort();
            format!("{names:?}").into_bytes()
        } else {
            fs::read(path).unwrap()
        }
    };
    for args in [
        &["sparse-checkout", "set", "a"][..],
        &["config", "--worktree", "core.sparseCheckoutCone", "false"][..],
        &["sparse-checkout", "disable"][..],
        &["sparse-checkout", "set", "--no-cone", "/x/"][..],
    ] {
        let paths = Vcs::sparse_watch_paths(&GitVcs::default(), &repo).unwrap();
        let before: Vec<_> = paths.iter().map(|path| snapshot(path)).collect();
        git(&repo, args);
        assert!(paths.iter().zip(before).any(|(path, old)| snapshot(path) != old), "no watched path changed for {args:?}");
    }
}

#[test]
fn sparse_watch_paths_stops_before_reading() {
    let tmp = TempDir::new("sparse-watch-stopped");
    let repo = init_repo(&tmp.join("repo"));
    git(&repo, &["sparse-checkout", "set", "a"]);
    assert!(repo.join(".git/info/sparse-checkout").exists());
    let handle = CancelHandle::new();
    handle.cancel();
    for (label, control, stop) in [
        ("deadline", CallControl::default().deadline(Duration::ZERO), Stop::DeadlinePassed),
        ("cancelled", CallControl::default().cancel(&handle), Stop::Cancelled),
    ] {
        assert_eq!(Vcs::sparse_watch_paths(&GitVcs::default().under(control), &repo),
            Err(VcsError::Stopped { stop, locks_left: vec![] }), "{label}");
    }
}
