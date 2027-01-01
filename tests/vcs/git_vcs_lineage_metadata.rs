use std::fs;

use crate::git_fixture::git_out;
use crate::test_repo::{add_worktree, git, init_repo, own_config, TempDir};
use ccvcslib::{GitVcs, Layer, Lineage, Revision, Vcs, VcsError};

#[test]
fn lineage_uses_linked_checkout_and_ignores_dirty_files() {
    let tmp = TempDir::new("lineage-metadata-linked");
    let repo = init_repo(&tmp.join("repo"));
    git(&repo, &["branch", "-M", "main"]);
    let linked = tmp.join("linked");
    add_worktree(&repo, &linked);
    git(&linked, &["commit", "-q", "--allow-empty", "-m", "linked"]);
    let commit = Revision(git_out(&linked, &["rev-parse", "HEAD"]));
    fs::write(linked.join("README.md"), "uncommitted change\n").unwrap();
    fs::write(linked.join("untracked"), "untracked\n").unwrap();
    let vcs = GitVcs::default();
    let layer = |branch: Option<&str>| Lineage::Layers(vec![Layer {
        branch: branch.map(str::to_owned), commit: commit.clone(), base: None, changes: vec![],
    }]);
    let subfolder = linked.join("src/deep");
    assert_eq!(Vcs::lineage(&vcs, &subfolder), Ok(layer(Some("linked"))));
    assert_eq!(Vcs::lineage_along(&vcs, &subfolder, &[]), Ok(layer(Some("linked"))));
    git(&linked, &["checkout", "-q", "--detach"]);
    assert_eq!(Vcs::lineage(&vcs, &subfolder), Ok(layer(None)));
    assert_eq!(Vcs::lineage_along(&vcs, &subfolder, &[]), Ok(layer(None)));
}

#[test]
fn lineage_watch_paths_use_linked_checkout_from_subfolder() {
    let tmp = TempDir::new("lineage-metadata-watches");
    let repo = init_repo(&tmp.join("repo"));
    git(&repo, &["branch", "-M", "main"]);
    let linked = tmp.join("linked");
    add_worktree(&repo, &linked);
    let vcs = GitVcs::default();
    let subfolder = linked.join("src/deep");
    let admin = repo.join(".git/worktrees/linked");
    let common = repo.join(".git");
    let paths = Vcs::lineage_watch_paths(&vcs, &subfolder).unwrap();
    assert_eq!(paths, vec![admin.join("HEAD"), common.join("refs/heads/linked"), common.join("config")]);
    git(&linked, &["checkout", "-q", "--detach"]);
    let paths = Vcs::lineage_watch_paths(&vcs, &subfolder).unwrap();
    assert_eq!(paths, vec![admin.join("HEAD"), common.join("config")]);
}

#[test]
fn lineage_uses_working_tree_with_separate_git_dir() {
    let tmp = TempDir::new("lineage-metadata-separate");
    let repo = tmp.join("repo");
    let store = tmp.join("separate-store");
    fs::create_dir_all(repo.join("src")).unwrap();
    git(&repo, &["init", "-q", "--separate-git-dir", store.to_str().unwrap()]);
    git(&repo, &["symbolic-ref", "HEAD", "refs/heads/main"]);
    own_config(&repo);
    git(&repo, &["commit", "-q", "--allow-empty", "-m", "first"]);
    let commit = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    let vcs = GitVcs::default();
    let subfolder = repo.join("src");
    assert_eq!(Vcs::lineage(&vcs, &subfolder), Ok(Lineage::Layers(vec![Layer {
        branch: Some("main".into()), commit, base: None, changes: vec![],
    }])));
    assert_eq!(Vcs::lineage_watch_paths(&vcs, &subfolder), Ok(vec![
        store.join("HEAD"), store.join("refs/heads/main"), store.join("config"),
    ]));
}

#[test]
fn lineage_unborn_has_no_commit() {
    let tmp = TempDir::new("lineage-metadata-unborn");
    let repo = tmp.join("repo");
    fs::create_dir(&repo).unwrap();
    git(&repo, &["init", "-q"]);
    git(&repo, &["symbolic-ref", "HEAD", "refs/heads/main"]);
    own_config(&repo);
    let vcs = GitVcs::default();
    assert_eq!(Vcs::lineage(&vcs, &repo), Err(VcsError::Failed("no commit".into())));
    assert_eq!(Vcs::lineage_along(&vcs, &repo, &[]), Err(VcsError::Failed("no commit".into())));
    let paths = Vcs::lineage_watch_paths(&vcs, &repo).unwrap();
    assert!(paths.contains(&repo.join(".git/HEAD")));
    assert!(paths.contains(&repo.join(".git/config")));
}

#[cfg(unix)]
fn assert_no_status_scan(watch: bool) {
    use crate::shell_quote::shell_quote;
    use crate::test_repo::hook;
    use std::process::{Command, Stdio};

    let tmp = TempDir::new("lineage-metadata-scan");
    let repo = init_repo(&tmp.join("repo"));
    git(&repo, &["branch", "-M", "main"]);
    let marker = tmp.join("scanned");
    let monitor = tmp.join("monitor");
    hook(&monitor, &format!("#!/bin/sh\nprintf scan >> {}\nexit 1\n", shell_quote(&marker)));
    git(&repo, &["config", "core.fsmonitor", monitor.to_str().unwrap()]);
    let status = Command::new("git")
        .args(["status", "--porcelain=v2", "--branch", "-z", "--untracked-files=no", "--no-renames", "--ignore-submodules=all"])
        .env("GIT_OPTIONAL_LOCKS", "0")
        .current_dir(&repo).stdout(Stdio::null()).stderr(Stdio::null()).status().unwrap();
    assert!(status.success());
    assert!(marker.exists(), "status must trigger the scan detector");
    fs::remove_file(&marker).unwrap();
    let vcs = GitVcs::default();
    if watch {
        assert!(Vcs::lineage_watch_paths(&vcs, &repo).unwrap().contains(&repo.join(".git/HEAD")));
    } else {
        let commit = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
        assert_eq!(Vcs::lineage(&vcs, &repo), Ok(Lineage::Layers(vec![Layer {
            branch: Some("main".into()), commit, base: None, changes: vec![],
        }])));
    }
    assert!(!marker.exists(), "lineage must not run a working-copy status scan");
}

#[cfg(unix)]
#[test]
fn lineage_does_not_scan_the_working_copy() {
    assert_no_status_scan(false);
}

#[cfg(unix)]
#[test]
fn lineage_watch_paths_does_not_scan_the_working_copy() {
    assert_no_status_scan(true);
}
