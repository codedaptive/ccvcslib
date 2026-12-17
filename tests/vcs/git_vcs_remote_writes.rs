// codechi:test zit
//! Remote writes and packing against local repositories and real git.

use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use ccvcslib::{FetchOutcome, GitVcs, OperationLabel, PushCheck, PushOutcome, PushRefusal, RefPush, Revision, Vcs, VcsError, VcsFailure};
use crate::git_fixture::{commit_all, git_out};
use crate::test_repo::{git, init_repo, TempDir};

fn with_remote(tmp: &TempDir) -> (PathBuf, PathBuf) {
    let repo = init_repo(&tmp.join("repo"));
    let bare = tmp.join("remote.git");
    fs::create_dir_all(&bare).unwrap();
    git(&bare, &["init", "-q", "--bare"]);
    crate::test_repo::own_config(&bare);
    git(&repo, &["remote", "add", "origin", bare.to_str().unwrap()]);
    (repo, bare)
}

fn ref_id(repo: &Path, name: &str) -> String {
    git_out(repo, &["for-each-ref", "--format=%(objectname)", name])
}

fn hook(path: &Path, script: &str) {
    fs::write(path, script).unwrap();
    #[cfg(unix)]
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn fetch_ref_forces_one_ref_without_other_writes_and_reports_failures() {
    let tmp = TempDir::new("fetch-ref");
    let (repo, bare) = with_remote(&tmp);
    git(&repo, &["branch", "alpha"]);
    git(&repo, &["tag", "-a", "v1", "-m", "release"]);
    git(&repo, &["push", "-q", "origin", "alpha", "v1"]);
    git(&repo, &["tag", "-d", "v1"]);
    git(&repo, &["update-ref", "-d", "refs/remotes/origin/alpha"]);
    let remote_id = ref_id(&bare, "refs/heads/alpha");
    fs::write(repo.join("README.md"), "local ahead\n").unwrap();
    let local_id = commit_all(&repo, "local ahead");
    git(&repo, &["update-ref", "refs/heads/got", &local_id]);
    let current = git_out(&repo, &["symbolic-ref", "HEAD"]);
    let vcs = GitVcs::default();
    assert_eq!(vcs.fetch_ref(&repo, "origin", "refs/heads/alpha", "refs/heads/got"), Ok(FetchOutcome::Fetched));
    assert_eq!(ref_id(&repo, "refs/heads/got"), remote_id);
    assert_eq!(git_out(&repo, &["for-each-ref", "refs/remotes"]), "");
    assert_eq!(git_out(&repo, &["for-each-ref", "refs/tags"]), "");
    assert!(!repo.join(".git/FETCH_HEAD").exists());
    assert_eq!(vcs.fetch_ref(&repo, "origin", "refs/heads/missing", "refs/heads/got"), Ok(FetchOutcome::MissingSource));
    assert_eq!(ref_id(&repo, "refs/heads/got"), remote_id);
    let Err(VcsError::Failed(VcsFailure { exit_status, .. })) = vcs.fetch_ref(&repo, "origin", "refs/heads/alpha", &current) else { panic!("checked-out branch must be refused") };
    assert_eq!(exit_status, Some(128));
    assert_eq!(ref_id(&repo, &current), local_id);
    assert!(matches!(vcs.fetch_ref(&repo, "nosuch", "refs/heads/alpha", "refs/heads/got"),
        Err(VcsError::Failed(VcsFailure { exit_status: Some(128), .. }))));
}

#[test]
fn push_refs_reports_ordered_outcomes_and_updates_tracking_refs() {
    let tmp = TempDir::new("push-refs");
    let (repo, bare) = with_remote(&tmp);
    let base = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    fs::write(repo.join("README.md"), "next\n").unwrap();
    let next = Revision(commit_all(&repo, "next"));
    for (name, id) in [("ff", &base), ("nonff", &next), ("at", &next), ("wrong", &next),
        ("exists", &next), ("delete", &next), ("same", &next), ("same_mne", &next), ("same_at", &next)] {
        git(&repo, &["push", "-q", "origin", &format!("{}:refs/heads/{name}", id.0)]);
    }
    git(&repo, &["fetch", "-q", "origin"]);
    let rows = [
        ("new", Some(next.clone()), PushCheck::MustNotExist, PushOutcome::Pushed, Some(&next)),
        ("ff", Some(next.clone()), PushCheck::FastForwardOnly, PushOutcome::Pushed, Some(&next)),
        ("nonff", Some(base.clone()), PushCheck::FastForwardOnly, PushOutcome::Refused(PushRefusal::NotFastForward), Some(&next)),
        ("at", Some(base.clone()), PushCheck::At(next.clone()), PushOutcome::Pushed, Some(&base)),
        ("wrong", Some(base.clone()), PushCheck::At(base.clone()), PushOutcome::Refused(PushRefusal::Stale), Some(&next)),
        ("exists", Some(base.clone()), PushCheck::MustNotExist, PushOutcome::Refused(PushRefusal::Stale), Some(&next)),
        ("delete", None, PushCheck::At(next.clone()), PushOutcome::Pushed, None),
        ("absent", None, PushCheck::At(next.clone()), PushOutcome::Refused(PushRefusal::Stale), None),
        ("same", Some(next.clone()), PushCheck::FastForwardOnly, PushOutcome::UpToDate, Some(&next)),
        ("same_mne", Some(next.clone()), PushCheck::MustNotExist, PushOutcome::UpToDate, Some(&next)),
        ("same_at", Some(next.clone()), PushCheck::At(next.clone()), PushOutcome::UpToDate, Some(&next)),
    ];
    assert_eq!(ref_id(&repo, "refs/remotes/origin/delete"), next.0);
    let pushes: Vec<_> = rows.iter().map(|(name, local, check, _, _)| RefPush {
        local: local.clone(), remote_ref: format!("refs/heads/{name}"), check: check.clone(),
    }).collect();
    let expected: Vec<_> = rows.iter().map(|(_, _, _, outcome, _)| outcome.clone()).collect();
    assert_eq!(GitVcs::default().push_refs(&repo, "origin", &pushes, None), Ok(expected));
    for (name, _, _, _, id) in rows {
        let expected = id.map_or("", |id| id.0.as_str());
        assert_eq!(ref_id(&bare, &format!("refs/heads/{name}")), expected, "remote {name}");
        assert_eq!(ref_id(&repo, &format!("refs/remotes/origin/{name}")), expected, "tracking {name}");
    }
}

#[test]
fn push_refs_atomic_reports_outcomes_and_changes_all_or_no_refs() {
    for case in ["stale", "both-good", "delete-and-move"] {
        let tmp = TempDir::new("push-atomic");
        let (repo, bare) = with_remote(&tmp);
        let base = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
        git(&repo, &["push", "-q", "origin", "HEAD:refs/heads/x", "HEAD:refs/heads/y", "HEAD:refs/heads/z"]);
        fs::write(repo.join("README.md"), "next\n").unwrap();
        let next = Revision(commit_all(&repo, "next"));
        let rows = [
            (
                "stale",
                vec![
                    RefPush { local: Some(next.clone()), remote_ref: "refs/heads/x".into(), check: PushCheck::At(next.clone()) },
                    RefPush { local: Some(next.clone()), remote_ref: "refs/heads/y".into(), check: PushCheck::At(base.clone()) },
                    RefPush { local: Some(base.clone()), remote_ref: "refs/heads/z".into(), check: PushCheck::At(base.clone()) },
                ],
                vec![PushOutcome::Refused(PushRefusal::Stale), PushOutcome::Refused(PushRefusal::Other("atomic push failed".into())), PushOutcome::UpToDate],
                [base.0.as_str(), base.0.as_str(), base.0.as_str()],
            ),
            (
                "both-good",
                vec![
                    RefPush { local: Some(next.clone()), remote_ref: "refs/heads/x".into(), check: PushCheck::At(base.clone()) },
                    RefPush { local: Some(next.clone()), remote_ref: "refs/heads/y".into(), check: PushCheck::At(base.clone()) },
                ],
                vec![PushOutcome::Pushed, PushOutcome::Pushed],
                [next.0.as_str(), next.0.as_str(), base.0.as_str()],
            ),
            (
                "delete-and-move",
                vec![
                    RefPush { local: None, remote_ref: "refs/heads/x".into(), check: PushCheck::At(base.clone()) },
                    RefPush { local: Some(next.clone()), remote_ref: "refs/heads/y".into(), check: PushCheck::At(base.clone()) },
                ],
                vec![PushOutcome::Pushed, PushOutcome::Pushed],
                ["", next.0.as_str(), base.0.as_str()],
            ),
        ];
        let (_, pushes, outcomes, remote_ids) = rows.into_iter().find(|(name, ..)| *name == case).unwrap();
        assert_eq!(GitVcs::default().push_refs_atomic(&repo, "origin", &pushes, None), Ok(outcomes), "{case}");
        for (name, expected) in ["x", "y", "z"].into_iter().zip(remote_ids) {
            assert_eq!(ref_id(&bare, &format!("refs/heads/{name}")), expected, "{case}: remote {name}");
        }
    }
}

#[test]
fn push_refs_atomic_fails_when_remote_does_not_advertise_atomic() {
    let tmp = TempDir::new("push-atomic-unsupported");
    let (repo, bare) = with_remote(&tmp);
    let base = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    git(&repo, &["push", "-q", "origin", "HEAD:refs/heads/x"]);
    fs::write(repo.join("README.md"), "next\n").unwrap();
    let next = Revision(commit_all(&repo, "next"));
    git(&bare, &["config", "receive.advertiseAtomic", "false"]);
    let pushes = [RefPush { local: Some(next), remote_ref: "refs/heads/x".into(), check: PushCheck::At(base.clone()) }];
    let Err(VcsError::Failed(failure)) = GitVcs::default().push_refs_atomic(&repo, "origin", &pushes, None) else {
        panic!("unsupported atomic push must fail");
    };
    assert!(failure.message.contains("does not support --atomic push"), "{}", failure.message);
    assert_eq!(failure.exit_status, Some(128));
    assert_eq!(ref_id(&bare, "refs/heads/x"), base.0);
}

#[test]
fn push_refs_to_a_url_moves_the_remote_ref() {
    let tmp = TempDir::new("push-remote-url");
    let (repo, bare) = with_remote(&tmp);
    let id = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    let url = bare.to_str().unwrap();
    for (name, remote) in [("exact", url.to_owned()), ("alternate", format!("{url}/"))] {
        let pushes = [RefPush { local: Some(id.clone()), remote_ref: format!("refs/heads/{name}"), check: PushCheck::MustNotExist }];
        assert_eq!(GitVcs::default().push_refs(&repo, &remote, &pushes, None), Ok(vec![PushOutcome::Pushed]), "push {name}");
        assert_eq!(ref_id(&bare, &format!("refs/heads/{name}")), id.0, "remote {name}");
    }
}

#[test]
fn push_refs_empty_skips_invalid_remote_and_hook() {
    let tmp = TempDir::new("push-empty");
    let repo = init_repo(&tmp.join("repo"));
    hook(&repo.join(".git/hooks/pre-push"), "#!/bin/sh\ntouch push-seen\n");
    assert_eq!(GitVcs::default().push_refs(&repo, "-x", &[], None), Ok(vec![]));
    assert!(!repo.join("push-seen").exists());
}

#[test]
fn push_refs_reports_remote_hook_decline() {
    let tmp = TempDir::new("push-remote-hook");
    let (repo, bare) = with_remote(&tmp);
    hook(&bare.join("hooks/pre-receive"), "#!/bin/sh\nexit 1\n");
    let id = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    let pushes = [RefPush { local: Some(id), remote_ref: "refs/heads/hooked".into(), check: PushCheck::MustNotExist }];
    assert_eq!(GitVcs::default().push_refs(&repo, "origin", &pushes, None), Ok(vec![PushOutcome::Refused(PushRefusal::HookDeclined)]));
    assert_eq!(ref_id(&bare, "refs/heads/hooked"), "");
}

#[test]
fn push_refs_reports_local_hook_error() {
    let tmp = TempDir::new("push-local-hook");
    let (repo, bare) = with_remote(&tmp);
    hook(&repo.join(".git/hooks/pre-push"), "#!/bin/sh\necho local-hook-marker >&2\nexit 1\n");
    let id = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    let pushes = [RefPush { local: Some(id), remote_ref: "refs/heads/hooked".into(), check: PushCheck::MustNotExist }];
    let Err(VcsError::Failed(failure)) = GitVcs::default().push_refs(&repo, "origin", &pushes, None) else { panic!("local hook must fail") };
    assert!(failure.message.contains("local-hook-marker"));
    assert_eq!(ref_id(&bare, "refs/heads/hooked"), "");
}

#[test]
fn push_refs_passes_label_to_pre_push_hook() {
    let tmp = TempDir::new("push-label");
    let (repo, bare) = with_remote(&tmp);
    hook(&repo.join(".git/hooks/pre-push"), "#!/bin/sh\nprintf '%s' \"$MORTAR_OP\" > label-seen\nexit 0\n");
    let id = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    let pushes = [RefPush { local: Some(id.clone()), remote_ref: "refs/heads/labelled".into(), check: PushCheck::MustNotExist }];
    let label = OperationLabel { name: "MORTAR_OP".into(), value: "push-1".into() };
    assert_eq!(GitVcs::default().push_refs(&repo, "origin", &pushes, Some(&label)), Ok(vec![PushOutcome::Pushed]));
    assert_eq!(fs::read_to_string(repo.join("label-seen")).unwrap(), "push-1");
    assert_eq!(ref_id(&bare, "refs/heads/labelled"), id.0);
}

#[test]
fn push_refs_atomic_follows_the_label_rules() {
    let allowed = OperationLabel { name: "Q69A_LABEL".into(), value: "atomic-1".into() };
    let git_name = OperationLabel { name: "GIT_DIR".into(), value: "atomic-1".into() };
    let line_break = OperationLabel { name: "Q69A_LABEL".into(), value: "atomic\n1".into() };
    let refused = || Err(VcsError::Failed("label not allowed".into()));
    // (case, label, has a push, answer, what the pre-push hook read or None when it did not run, ref pushed)
    let rows = [
        ("label set for the hook", Some(&allowed), true, Ok(vec![PushOutcome::Pushed]), Some("atomic-1"), true),
        ("no label sets nothing", None, true, Ok(vec![PushOutcome::Pushed]), Some("unset"), true),
        ("GIT_ name refused", Some(&git_name), true, refused(), None, false),
        ("line break refused", Some(&line_break), true, refused(), None, false),
        ("no pushes skips the check", Some(&git_name), false, Ok(vec![]), None, false),
    ];
    for (case, label, has_push, answer, seen, pushed) in rows {
        let tmp = TempDir::new("push-atomic-label");
        let (repo, bare) = with_remote(&tmp);
        hook(&repo.join(".git/hooks/pre-push"), "#!/bin/sh\nprintf '%s' \"${Q69A_LABEL-unset}\" > label-seen\nexit 0\n");
        let id = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
        let push = RefPush { local: Some(id.clone()), remote_ref: "refs/heads/labelled".into(), check: PushCheck::MustNotExist };
        let pushes = if has_push { vec![push] } else { vec![] };
        assert_eq!(GitVcs::default().push_refs_atomic(&repo, "origin", &pushes, label), answer, "{case}");
        assert_eq!(fs::read_to_string(repo.join("label-seen")).ok().as_deref(), seen, "{case}: hook");
        assert_eq!(ref_id(&bare, "refs/heads/labelled"), if pushed { id.0.as_str() } else { "" }, "{case}: remote");
    }
}

#[test]
fn pack_store_packs_loose_objects_and_skips_held_maintenance_lock() {
    let tmp = TempDir::new("pack-store");
    let repo = tmp.join("repo");
    fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q"]);
    crate::test_repo::own_config(&repo);
    for i in 0..3 {
        fs::write(repo.join("blob"), format!("blob {i}")).unwrap();
        let id = git_out(&repo, &["hash-object", "-w", "blob"]);
        git(&repo, &["update-ref", &format!("refs/tags/blob-{i}"), &id]);
    }
    let count = |key: &str| -> u64 {
        git_out(&repo, &["count-objects", "-v"]).lines()
            .find_map(|line| line.strip_prefix(key)) .unwrap().trim().parse().unwrap()
    };
    assert!(count("count:") > 0);
    let vcs = GitVcs::default();
    assert_eq!(vcs.pack_store(&repo), Ok(()));
    assert_eq!(count("count:"), 0);
    assert!(count("packs:") >= 1);
    fs::write(repo.join(".git/objects/maintenance.lock"), "held").unwrap();
    fs::write(repo.join("blob"), "locked blob").unwrap();
    git(&repo, &["hash-object", "-w", "blob"]);
    assert_eq!(vcs.pack_store(&repo), Ok(()));
    assert_eq!(count("count:"), 1);
}
