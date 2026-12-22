// codechi:test zit
//! Reads use the stored objects even when git has replacement refs, and a failed read carries no graft-file hint.

use std::fs;
use std::process::Command;

use ccvcslib::{GitVcs, Revision, Vcs, VcsError};
use crate::git_fixture::{commit_all, git_out, object_present, partial_clone};
use crate::test_repo::{git, init_repo, TempDir};

#[test]
fn no_refresh_stored_commits_between_failure_excludes_graft_hint() {
    let tmp = TempDir::new("stored-graft-hint");
    let repo = init_repo(&tmp.join("repo"));
    let tip = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    let absent = Revision("1111111111111111111111111111111111111111".into());
    let plain = Command::new("git").current_dir(&repo)
        .env("GIT_GRAFT_FILE", "/dev/null")
        .env_remove("GIT_ADVICE")
        .args(["rev-list", "--topo-order", "--reverse", "--end-of-options", &tip.0, &format!("^{}", absent.0)])
        .output().unwrap();
    assert!(String::from_utf8_lossy(&plain.stderr).contains("hint:"));
    let Err(VcsError::Failed(failure)) = GitVcs::default().commits_between(&repo, &absent, &tip)
        else { panic!("expected Failed") };
    assert!(!failure.message.contains("hint:"), "{}", failure.message);
}

#[test]
fn commit_details_reads_stored_commit() {
    let tmp = TempDir::new("stored-commit");
    let repo = init_repo(&tmp.join("repo"));
    let original = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    let original_tree = Revision(git_out(&repo, &["rev-parse", "HEAD^{tree}"]));
    fs::write(repo.join("README.md"), "replacement tree\n").unwrap();
    let replacement = commit_all(&repo, "replacement message");
    git(&repo, &["replace", &original.0, &replacement]);
    let details = GitVcs::default().commit_details(&repo, &original).unwrap();
    assert_eq!(details.tree, original_tree);
    assert_eq!(details.message, "init\n");
}

#[test]
fn is_ancestor_reads_stored_parents() {
    let tmp = TempDir::new("stored-parents");
    let repo = init_repo(&tmp.join("repo"));
    let parent = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    fs::write(repo.join("child"), "child\n").unwrap();
    let child = Revision(commit_all(&repo, "child"));
    git(&repo, &["checkout", "--orphan", "unrelated"]);
    git(&repo, &["rm", "-r", "--cached", "."]);
    fs::write(repo.join("unrelated"), "unrelated\n").unwrap();
    let unrelated = commit_all(&repo, "unrelated");
    git(&repo, &["replace", &child.0, &unrelated]);
    assert_eq!(GitVcs::default().is_ancestor(&repo, &parent, &child), Ok(true));
}

#[test]
fn stored_contents_does_not_fetch_missing_blob() {
    let tmp = TempDir::new("stored-no-lazy-fetch");
    let (repo, _, blob) = partial_clone(&tmp.path);
    let result = GitVcs::default().stored_contents(&repo, std::slice::from_ref(&blob));
    assert!(matches!(result, Err(VcsError::Failed(_))), "{result:?}");
    assert!(!object_present(&repo, &blob));
}

#[test]
fn stored_contents_reads_stored_blob() {
    let tmp = TempDir::new("stored-blob");
    let repo = init_repo(&tmp.join("repo"));
    let original = git_out(&repo, &["rev-parse", "HEAD:README.md"]);
    fs::write(repo.join("replacement"), "replacement bytes\n").unwrap();
    let replacement = git_out(&repo, &["hash-object", "-w", "replacement"]);
    git(&repo, &["replace", &original, &replacement]);
    assert_eq!(GitVcs::default().stored_contents(&repo, &[original]), Ok(vec![b"# fixture\n".to_vec()]));
}

#[test]
fn stored_contents_up_to_reads_past_large_blob() {
    let tmp = TempDir::new("stored-large-blob");
    let repo = init_repo(&tmp.join("repo"));
    let mut bytes = b"0123456789".to_vec();
    bytes.resize(200_000, 0);
    fs::write(repo.join("large"), bytes).unwrap();
    let large = git_out(&repo, &["hash-object", "-w", "large"]);
    let small = git_out(&repo, &["rev-parse", "HEAD:README.md"]);
    assert_eq!(GitVcs::default().stored_contents_up_to(&repo, &[large, small], 10),
        Ok(vec![b"0123456789".to_vec(), b"# fixture\n".to_vec()]));
}
