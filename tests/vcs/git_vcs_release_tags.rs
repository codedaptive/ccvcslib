// codechi:test zut
//! `GitVcs::release_tags` against a local bare remote (no network), a missing folder and outside a repository:
//! tag listings and failures, and `git_run` draining a git that writes far more stderr than a pipe holds.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use crate::test_repo::{git, init_repo, TempDir};
use ccvcslib::{GitVcs, VcsError, VcsFailure};

use crate::git_fixture::git_out;

/// A repository whose `origin` is a bare repository in the same temp folder, holding the tags `v1.0.0` and
/// `v1.1.0` on HEAD; returns the repository and HEAD's id.
fn with_remote(tmp: &TempDir) -> (PathBuf, String) {
    let repo = init_repo(&tmp.join("repo"));
    let bare = tmp.join("remote.git");
    std::fs::create_dir_all(&bare).unwrap();
    git(&bare, &["init", "-q", "--bare"]);
    crate::test_repo::own_config(&bare);
    git(&repo, &["remote", "add", "origin", bare.to_str().unwrap()]);
    git(&repo, &["tag", "v1.0.0"]);
    git(&repo, &["tag", "v1.1.0"]);
    git(&repo, &["push", "-q", "origin", "v1.0.0", "v1.1.0"]);
    let head = git_out(&repo, &["rev-parse", "HEAD"]);
    (repo, head)
}

#[test]
fn release_tags_lists_the_remotes_tags() {
    let tmp = TempDir::new("vcs-tags");
    let (repo, head) = with_remote(&tmp);
    let expected = format!("{head}\trefs/tags/v1.0.0\n{head}\trefs/tags/v1.1.0");
    assert_eq!(GitVcs::default().release_tags(&repo), Ok(expected));
}

#[test]
fn release_tags_without_an_origin_is_failed_with_gits_status_and_first_line() {
    let tmp = TempDir::new("vcs-tags-none");
    let repo = init_repo(&tmp.join("repo"));
    let result = GitVcs::default().release_tags(&repo);
    let Err(VcsError::Failed(failure)) = result else { panic!("not git's failure: {result:?}") };
    assert_eq!(failure.message, "128: fatal: 'origin' does not appear to be a git repository");
    assert_eq!(failure.exit_status, Some(128));
}

#[test]
fn release_tags_of_a_missing_folder_is_not_a_working_copy() {
    let tmp = TempDir::new("vcs-tags-missing");
    let dir = tmp.join("missing");
    assert!(!dir.exists());
    assert_eq!(GitVcs::default().release_tags(&dir), Err(VcsError::NotAWorkingCopy));
    assert!(!dir.exists());
}

#[test]
fn release_tags_outside_a_repository_is_gits_remote_failure() {
    let tmp = TempDir::new("vcs-tags-outside");
    let dir = &tmp.path;
    for ancestor in dir.ancestors() {
        assert!(!ancestor.join(".git").exists(), "repository ancestor: {}", ancestor.display());
    }
    let result = GitVcs::default().release_tags(dir);
    let Err(VcsError::Failed(failure)) = result else { panic!("not git's failure: {result:?}") };
    assert_eq!(failure.exit_status, Some(128));
    assert_eq!(failure.message, "128: fatal: 'origin' does not appear to be a git repository");
}

#[test]
fn a_git_flooding_stderr_is_drained_and_answers() {
    let tmp = TempDir::new("vcs-tags-noisy");
    let (repo, _) = with_remote(&tmp);
    // About 1 MB on stderr, many times a pipe's buffer: undrained, git would block writing it until the stall
    // bound stopped it, and the answer would be Unavailable, not git's failure.
    let flood = "sh -c 'yes flooded-stderr-line | head -c 1000000 >&2; exit 3'";
    git(&repo, &["config", "remote.origin.uploadpack", flood]);
    let began = Instant::now();
    let answer = GitVcs::default().release_tags(&repo);
    let Err(VcsError::Failed(VcsFailure { message, .. })) = answer else { panic!("not git's failure: {answer:?}") };
    assert!(message.ends_with(": flooded-stderr-line"), "{message}");
    assert!(began.elapsed() < Duration::from_secs(600), "hang guard");
}
