// codechi:test zut
//! Watch paths for HEAD moves, against real git repositories.
//!
//! Expected paths are joined to the test folder and never canonicalized: the answer is not made canonical (spec
//! question 86), and on Windows canonicalize adds a `\\?\` the answer never has; `TempDir` is already canonical.

use crate::git_fixture::git_out;
use crate::test_repo::{add_worktree, git, init_repo, own_config, TempDir};
use ccvcslib::{GitVcs, Vcs, VcsError, VcsReads};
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
fn packed_nested_branch_watches_existing_ancestor() {
    let tmp = TempDir::new("head-watch-nested");
    let repo = init_repo(&tmp.join("repo"));
    git(&repo, &["switch", "-q", "-c", "a/b"]);
    git(&repo, &["pack-refs", "--all"]);
    let dot = repo.join(".git");
    assert!(!dot.join("refs/heads/a").exists());
    assert_eq!(Vcs::head_watch_paths(&GitVcs::default(), &repo).unwrap(), vec![dot.join("HEAD"), dot.join("refs/heads"), dot.join("packed-refs")]);
}

#[test]
fn unborn_branch_watches_heads_folder() {
    let tmp = TempDir::new("head-watch-unborn");
    let repo = tmp.join("repo");
    fs::create_dir(&repo).unwrap();
    git(&repo, &["init", "-q", "-b", "unborn"]);
    let dot = repo.join(".git");
    assert_eq!(Vcs::head_watch_paths(&GitVcs::default(), &repo).unwrap(), vec![dot.join("HEAD"), dot.join("refs/heads")]);
}

#[test]
fn detached_head_ignores_packed_refs() {
    let tmp = TempDir::new("head-watch-detached");
    let repo = init_repo(&tmp.join("repo"));
    git(&repo, &["pack-refs", "--all"]);
    git(&repo, &["checkout", "-q", "--detach"]);
    assert!(repo.join(".git/packed-refs").is_file());
    assert_eq!(Vcs::head_watch_paths(&GitVcs::default(), &repo).unwrap(), vec![repo.join(".git/HEAD")]);
}

#[test]
fn linked_branch_uses_own_head_and_common_refs() {
    let tmp = TempDir::new("head-watch-linked");
    let repo = init_repo(&tmp.join("repo"));
    git(&repo, &["pack-refs", "--all"]);
    let linked = tmp.join("linked");
    add_worktree(&repo, &linked);
    let common = repo.join(".git");
    let admin = common.join("worktrees/linked");
    assert!(common.join("packed-refs").is_file());
    assert_eq!(Vcs::head_watch_paths(&GitVcs::default(), &linked).unwrap(), vec![admin.join("HEAD"), common.join("refs/heads/linked"), common.join("packed-refs")]);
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
fn symbolic_head_target_is_not_followed() {
    let tmp = TempDir::new("head-watch-symbolic");
    let repo = init_repo(&tmp.join("repo"));
    git(&repo, &["branch", "-M", "main"]);
    git(&repo, &["symbolic-ref", "refs/heads/sym", "refs/heads/main"]);
    git(&repo, &["symbolic-ref", "HEAD", "refs/heads/sym"]);
    let dot = repo.join(".git");
    assert!(!dot.join("packed-refs").exists());
    assert_eq!(Vcs::head_watch_paths(&GitVcs::default(), &repo).unwrap(), vec![dot.join("HEAD"), dot.join("refs/heads/sym")]);
}

#[test]
fn separate_git_dir_without_commondir() {
    let tmp = TempDir::new("head-watch-separate");
    let repo = tmp.join("repo");
    let admin = tmp.join("admin");
    git(&tmp.join("."), &["init", "-q", "-b", "main", "--separate-git-dir", admin.to_str().unwrap(), repo.to_str().unwrap()]);
    own_config(&repo);
    git(&repo, &["commit", "-q", "--allow-empty", "-m", "init"]);
    assert!(!admin.join("commondir").exists());
    assert!(!admin.join("packed-refs").exists());
    assert_eq!(Vcs::head_watch_paths(&GitVcs::default(), &repo).unwrap(), vec![admin.join("HEAD"), admin.join("refs/heads/main")]);
}

#[test]
fn invalid_head_and_absent_dot_git_fail_with_named_cause() {
    let tmp = TempDir::new("head-watch-failed");
    let plain = tmp.join("plain");
    fs::create_dir(&plain).unwrap();
    let repo = init_repo(&tmp.join("repo"));
    // Joined part by part: the message names `<repo>\.git\HEAD` on Windows, and `contains` compares text, not paths.
    let head = repo.join(".git").join("HEAD");
    fs::write(&head, "garbage\n").unwrap();
    for (dir, named) in [(&plain, "no .git of its own".to_owned()), (&repo, head.to_string_lossy().into_owned())] {
        match Vcs::head_watch_paths(&GitVcs::default(), dir) {
            Err(VcsError::Failed(failure)) => assert!(failure.message.contains(&named), "{}: {}", dir.display(), failure.message),
            other => panic!("{}: expected Failed, got {other:?}", dir.display()),
        }
    }
}

#[test]
fn linked_per_worktree_ref_uses_own_directory() {
    let tmp = TempDir::new("head-watch-per-worktree");
    let repo = init_repo(&tmp.join("repo"));
    let linked = tmp.join("linked");
    add_worktree(&repo, &linked);
    let admin = repo.join(".git").join("worktrees/linked");
    fs::create_dir_all(admin.join("refs/worktree")).unwrap();
    fs::write(admin.join("HEAD"), "ref: refs/worktree/x\n").unwrap();
    assert_eq!(git_out(&linked, &["symbolic-ref", "HEAD"]), "refs/worktree/x");
    assert_eq!(Vcs::head_watch_paths(&GitVcs::default(), &linked).unwrap(), vec![admin.join("HEAD"), admin.join("refs/worktree")]);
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
