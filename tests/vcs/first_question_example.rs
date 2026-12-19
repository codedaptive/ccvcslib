// codechi:test zit
//! `GitVcs::revision` against real git: a full id for a commit, NotAWorkingCopy outside a working copy or for a
//! missing folder, and Failed 128 in a repository with no commit.

use ccvcslib::{GitVcs, Vcs, VcsError, VcsFailure};
use crate::git_fixture::git_out;
use crate::test_repo::{git, init_repo, TempDir};

#[test]
fn revision_in_a_repository_with_a_commit_is_a_full_id() {
    let tmp = TempDir::new("first-question-commit");
    let dir = init_repo(&tmp.join("repo"));
    let rev = GitVcs::default().revision(&dir).expect("revision");
    assert!(rev.0.len() == 40 && rev.0.chars().all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)), "{rev:?}");
    assert_eq!(rev.0, git_out(&dir, &["rev-parse", "HEAD"]));
}

#[test]
fn revision_outside_a_working_copy_is_not_a_working_copy() {
    let tmp = TempDir::new("first-question-outside");
    let dir = tmp.join("plain");
    std::fs::create_dir_all(&dir).expect("create plain folder");
    // TempDir sits under $TMPDIR, outside any repository; this walk proves it.
    for ancestor in dir.ancestors() {
        assert!(!ancestor.join(".git").exists(), "repository ancestor: {}", ancestor.display());
    }
    assert_eq!(GitVcs::default().revision(&dir), Err(VcsError::NotAWorkingCopy));
}

#[test]
fn revision_in_a_repository_with_no_commit_is_gits_128() {
    let tmp = TempDir::new("first-question-empty");
    let dir = tmp.join("repo");
    std::fs::create_dir_all(&dir).expect("create repository folder");
    git(&dir, &["init", "-q"]);
    let answer = GitVcs::default().revision(&dir);
    assert!(matches!(answer, Err(VcsError::Failed(VcsFailure { exit_status: Some(128), .. }))), "{answer:?}");
}

#[test]
fn revision_of_a_folder_that_does_not_exist_is_not_a_working_copy() {
    let tmp = TempDir::new("first-question-missing");
    let dir = tmp.join("missing");
    assert!(!dir.exists(), "missing folder already exists: {}", dir.display());
    // Spec section 26: a missing folder is not a working copy.
    assert_eq!(GitVcs::default().revision(&dir), Err(VcsError::NotAWorkingCopy));
}
