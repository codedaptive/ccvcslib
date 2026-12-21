// codechi:test zit
use std::path::PathBuf;

use crate::test_repo::{git, init_repo, TempDir};
use ccvcslib::{GitVcs, VcsError};

use crate::git_fixture::git_out;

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
