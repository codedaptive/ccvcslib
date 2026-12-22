// codechi:test zit
//! The git 2.46.0 floor's graft advice and working-copy dry run.

use std::path::{Path, PathBuf};
use std::process::Command;
use ccvcslib::{GitVcs, MoveOutcome, Revision, Vcs, VcsError};
use crate::git_fixture::{commit_all, git_out, graft_commit};
use crate::test_repo::{git, init_repo, TempDir};

fn floor_repo(tmp: &TempDir) -> PathBuf {
    let repo = init_repo(&tmp.join("repo"));
    let found = GitVcs::default().system_version(&repo).unwrap().found;
    assert_eq!(found, "2.46.0", "needs git 2.46.0 first on PATH (the floor build)");
    repo
}

fn assert_graft_advice_silenced(repo: &Path) {
    let tip = Revision(git_out(repo, &["rev-parse", "HEAD"]));
    graft_commit(repo, &tip.0, &[]);
    let absent = Revision("1111111111111111111111111111111111111111".into());
    let graft = repo.join(git_out(repo, &["rev-parse", "--git-path", "info/grafts"]));
    let plain = Command::new("git").current_dir(repo).env("GIT_GRAFT_FILE", graft).env_remove("GIT_ADVICE")
        .args(["rev-list", "--topo-order", "--reverse", "--end-of-options", &tip.0, &format!("^{}", absent.0)])
        .output().unwrap();
    assert!(String::from_utf8_lossy(&plain.stderr).contains("hint:"));
    let Err(VcsError::Failed(failure)) = GitVcs::default().commits_between(repo, &absent, &tip)
        else { panic!("expected Failed") };
    assert!(!failure.message.contains("hint:"), "{}", failure.message);
}

#[test]
fn graft_advice_is_silenced_with_a_graft_file() {
    let tmp = TempDir::new("graft-advice");
    assert_graft_advice_silenced(&init_repo(&tmp.join("repo")));
}

#[test]
#[ignore = "needs git 2.46.0 first on PATH (the floor build)"]
fn floor_graft_advice_is_silenced() {
    let tmp = TempDir::new("floor-advice");
    assert_graft_advice_silenced(&floor_repo(&tmp));
}

#[test]
#[ignore = "needs git 2.46.0 first on PATH (the floor build)"]
fn floor_move_working_copy_dry_run() {
    let tmp = TempDir::new("floor-move");
    let repo = floor_repo(&tmp);
    let from = Revision(git_out(&repo, &["rev-parse", "HEAD^{tree}"]));
    std::fs::write(repo.join("README.md"), "second\n").unwrap();
    commit_all(&repo, "second");
    let to = Revision(git_out(&repo, &["rev-parse", "HEAD^{tree}"]));
    git(&repo, &["checkout", "-q", "HEAD^", "--", "README.md"]);
    assert_eq!(GitVcs::default().move_working_copy(&repo, &from, &to), Ok(MoveOutcome::Moved));
    assert_eq!(std::fs::read(repo.join("README.md")).unwrap(), b"second\n");
}
