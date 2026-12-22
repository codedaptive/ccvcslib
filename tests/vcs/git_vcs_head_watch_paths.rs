// codechi:test zit

use crate::git_fixture::git_out;
use crate::test_repo::{add_worktree, git, init_repo, own_config, TempDir};
use ccvcslib::{GitVcs, Vcs, VcsReads};
use std::fs;
use std::path::Path;

#[test]
fn loose_packed_and_new_loose_branch() {
    let tmp = TempDir::new("head-watch-packed");
    let repo = init_repo(&tmp.join("repo"));
    let branch = git_out(&repo, &["symbolic-ref", "--short", "HEAD"]);
    let dot = repo.join(".git");
    let head = dot.join("HEAD");
    let loose = dot.join("refs/heads").join(branch);
    let packed = dot.join("packed-refs");
    assert!(!packed.exists());
    assert_eq!(Vcs::head_watch_paths(&GitVcs::default(), &repo).unwrap(), vec![head.clone(), loose.clone()]);

    git(&repo, &["pack-refs", "--all"]);
    assert!(!loose.exists());
    assert_eq!(Vcs::head_watch_paths(&GitVcs::default(), &repo).unwrap(), vec![head.clone(), dot.join("refs/heads"), packed.clone()]);

    git(&repo, &["commit", "-q", "--allow-empty", "-m", "next"]);
    assert_eq!(Vcs::head_watch_paths(&GitVcs::default(), &repo).unwrap(), vec![head, loose, packed]);
}

#[test]
fn reftable_main_and_linked_stacks() {
    let tmp = TempDir::new("head-watch-reftable");
    let repo = tmp.join("repo");
    fs::create_dir(&repo).unwrap();
    git(&repo, &["init", "-q", "--ref-format=reftable", "-b", "main"]);
    own_config(&repo);
    git(&repo, &["commit", "-q", "--allow-empty", "-m", "init"]);
    let linked = tmp.join("linked");
    add_worktree(&repo, &linked);
    let common = repo.join(".git");
    let admin = common.join("worktrees/linked");
    assert_eq!(Vcs::head_watch_paths(&GitVcs::default(), &repo).unwrap(), vec![repo.join(".git/reftable/tables.list")]);
    assert_eq!(VcsReads::head_watch_paths(&GitVcs::default(), &linked).unwrap(), vec![admin.join("reftable/tables.list"), common.join("reftable/tables.list")]);
}

#[test]
fn watched_paths_change_for_commit_switch_and_detach() {
    let tmp = TempDir::new("head-watch-moves");
    let repo = init_repo(&tmp.join("repo"));
    git(&repo, &["branch", "other"]);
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
        &["commit", "-q", "--allow-empty", "-m", "next"][..],
        &["switch", "-q", "other"][..],
        &["checkout", "-q", "--detach"][..],
    ] {
        let paths = Vcs::head_watch_paths(&GitVcs::default(), &repo).unwrap();
        let before: Vec<_> = paths.iter().map(|path| snapshot(path)).collect();
        git(&repo, args);
        assert!(paths.iter().zip(before).any(|(path, old)| snapshot(path) != old), "no watched path changed for {args:?}");
    }
}
