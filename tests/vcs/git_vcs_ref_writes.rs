// codechi:test zut
//! Ref transactions and working-copy HEAD writes against real git.

use std::fs;
use ccvcslib::{Expected, GitVcs, MoveRefsOutcome, RefMove, Revision, Vcs, VcsError};
#[cfg(unix)]
use ccvcslib::OperationLabel;
use crate::git_fixture::{assert_index_unchanged, commit_all, git_out, stale_file_and_index_snapshot};
use crate::test_repo::{add_worktree, git, init_repo, TempDir};

fn movement(name: &str, expected: Expected, new: Option<Revision>) -> RefMove {
    RefMove { name: name.into(), expected, new }
}

#[cfg(unix)]
fn failed<T: std::fmt::Debug>(result: Result<T, VcsError>, status: Option<i32>, message: Option<&str>) {
    let Err(VcsError::Failed(failure)) = result else { panic!("expected Failed, got {result:?}") };
    assert_eq!(failure.exit_status, status);
    if let Some(message) = message { assert_eq!(failure.message, message); }
    else { assert!(!failure.message.is_empty()); }
}

#[cfg(unix)]
fn hook(repo: &std::path::Path, script: &str) {
    use std::os::unix::fs::PermissionsExt;
    let path = repo.join(".git/hooks/reference-transaction");
    fs::write(&path, script).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn move_refs_transaction_and_stale_order() {
    let tmp = TempDir::new("ref-transaction");
    let repo = init_repo(&tmp.join("repo"));
    let old = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    fs::write(repo.join("README.md"), "second\n").unwrap();
    let new = Revision(commit_all(&repo, "second"));
    for name in ["update", "delete", "zeta", "alpha", "valid"] {
        git(&repo, &["update-ref", &format!("refs/heads/{name}"), &old.0]);
    }
    let vcs = GitVcs::default();
    let moves = [
        movement("refs/heads/create", Expected::MustNotExist, Some(new.clone())),
        movement("refs/heads/update", Expected::At(old.clone()), Some(new.clone())),
        movement("refs/heads/delete", Expected::At(old.clone()), None),
    ];
    assert_eq!(vcs.move_refs(&repo, &moves, None), Ok(MoveRefsOutcome::Moved));
    for name in ["create", "update"] {
        assert_eq!(git_out(&repo, &["rev-parse", &format!("refs/heads/{name}")]), new.0, "{name}");
    }
    assert_eq!(git_out(&repo, &["for-each-ref", "--format=%(refname)", "refs/heads/delete"]), "");
    for (moves, stale) in [
        (vec![movement("refs/heads/zeta", Expected::At(new.clone()), Some(new.clone())),
              movement("refs/heads/alpha", Expected::At(new.clone()), Some(new.clone())),
              movement("refs/heads/valid", Expected::At(old.clone()), Some(new.clone()))], "refs/heads/zeta"),
        (vec![movement("refs/heads/alpha", Expected::MustNotExist, Some(new.clone())),
              movement("refs/heads/valid", Expected::At(old.clone()), Some(new.clone()))], "refs/heads/alpha"),
    ] {
        assert_eq!(vcs.move_refs(&repo, &moves, None), Ok(MoveRefsOutcome::Stale { name: stale.into() }));
        for name in ["zeta", "alpha", "valid"] {
            assert_eq!(git_out(&repo, &["rev-parse", &format!("refs/heads/{name}")]), old.0, "{name}");
        }
    }
}

#[cfg(unix)]
#[test]
fn move_refs_git_refusals_are_not_stale() {
    let tmp = TempDir::new("ref-refusal");
    let repo = init_repo(&tmp.join("repo"));
    let old = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    fs::write(repo.join("README.md"), "second\n").unwrap();
    let new = Revision(commit_all(&repo, "second"));
    git(&repo, &["update-ref", "refs/heads/target", &old.0]);
    let moves = [movement("refs/heads/target", Expected::At(old.clone()), Some(new))];
    for reason in ["lock", "hook"] {
        if reason == "lock" { fs::write(repo.join(".git/refs/heads/target.lock"), "held").unwrap(); }
        else { hook(&repo, "#!/bin/sh\necho hook-refused >&2\nexit 1\n"); }
        let result = GitVcs::default().move_refs(&repo, &moves, None);
        let Err(VcsError::Failed(failure)) = result else { panic!("{reason}: {result:?}") };
        assert!(failure.exit_status.is_some(), "{reason}");
        assert!(!failure.message.is_empty(), "{reason}");
        if reason == "hook" { assert!(failure.message.contains("hook-refused")); }
        assert_eq!(git_out(&repo, &["rev-parse", "refs/heads/target"]), old.0);
        if reason == "lock" { fs::remove_file(repo.join(".git/refs/heads/target.lock")).unwrap(); }
    }
}

#[cfg(unix)]
#[test]
fn move_refs_operation_label() {
    if std::env::var_os("CCVCSLIB_LABEL_TEST_CHILD").is_none() {
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "git_vcs_ref_writes::move_refs_operation_label"])
            .env("CCVCSLIB_LABEL_TEST_CHILD", "1").env("MORTAR_OP", "inherited").output().unwrap();
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(out.status.success() && stdout.contains("1 passed"), "{stdout}{}", String::from_utf8_lossy(&out.stderr));
        return;
    }
    let tmp = TempDir::new("ref-label");
    let repo = init_repo(&tmp.join("repo"));
    let id = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    hook(&repo, "#!/bin/sh\nprintf '%s' \"${MORTAR_OP-unset}\" > label-seen\n");
    let vcs = GitVcs::default();
    for (name, label, expected) in [
        ("refs/heads/labeled", Some(OperationLabel { name: "MORTAR_OP".into(), value: "land-42".into() }), "land-42"),
        ("refs/heads/unlabeled", None, "inherited"),
    ] {
        let moves = [movement(name, Expected::MustNotExist, Some(id.clone()))];
        assert_eq!(vcs.move_refs(&repo, &moves, label.as_ref()), Ok(MoveRefsOutcome::Moved));
        assert_eq!(fs::read_to_string(repo.join("label-seen")).unwrap(), expected);
    }
    let moves = [movement("refs/heads/refused", Expected::MustNotExist, Some(id))];
    for name in ["GIT_FOO", "PATH", "LD_X", "lowercase"] {
        let label = OperationLabel { name: name.into(), value: "land-42".into() };
        failed(vcs.move_refs(&repo, &moves, Some(&label)), None, Some("label not allowed"));
        assert_eq!(git_out(&repo, &["for-each-ref", "--format=%(refname)", "refs/heads/refused"]), "");
    }
}

#[cfg(unix)]
#[test]
fn put_on_branch_operation_label_reaches_reference_transaction_hook() {
    let tmp = TempDir::new("head-label");
    let repo = init_repo(&tmp.join("repo"));
    git(&repo, &["branch", "destination"]);
    hook(&repo, "#!/bin/sh\nprintf '%s' \"${MORTAR_OP-unset}\" > label-seen\n");
    let label = OperationLabel { name: "MORTAR_OP".into(), value: "land-42".into() };
    assert_eq!(GitVcs::default().put_on_branch(&repo, "refs/heads/destination", Some(&label)), Ok(()));
    assert_eq!(git_out(&repo, &["symbolic-ref", "HEAD"]), "refs/heads/destination");
    assert_eq!(fs::read_to_string(repo.join("label-seen")).unwrap(), "land-42");
}

#[test]
fn put_on_branch_changes_only_the_requested_head() {
    let tmp = TempDir::new("put-on-branch");
    let repo = init_repo(&tmp.join("repo"));
    git(&repo, &["branch", "destination"]);
    let original = git_out(&repo, &["symbolic-ref", "HEAD"]);
    let copy = tmp.join("copy");
    add_worktree(&repo, &copy);
    let copy_original = git_out(&copy, &["symbolic-ref", "HEAD"]);
    let bytes = fs::read(repo.join("README.md")).unwrap();
    let index = stale_file_and_index_snapshot(&repo);
    let vcs = GitVcs::default();
    assert_eq!(vcs.put_on_branch(&repo, "refs/heads/destination", None), Ok(()));
    assert_eq!(git_out(&repo, &["symbolic-ref", "HEAD"]), "refs/heads/destination");
    assert_eq!(fs::read(repo.join("README.md")).unwrap(), bytes);
    assert_index_unchanged(&repo, index, "after put_on_branch to destination");
    let result = vcs.put_on_branch(&repo, "refs/heads/missing", None);
    assert!(matches!(result, Err(VcsError::Failed(_))), "{result:?}");
    assert_eq!(git_out(&repo, &["symbolic-ref", "HEAD"]), "refs/heads/destination");
    assert_eq!(vcs.put_on_branch(&copy, &original, None), Ok(()));
    assert_eq!(git_out(&copy, &["symbolic-ref", "HEAD"]), original);
    assert_ne!(copy_original, original);
    assert_eq!(git_out(&repo, &["symbolic-ref", "HEAD"]), "refs/heads/destination");
}
