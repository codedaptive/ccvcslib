// codechi:test zit
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use ccvcslib::{GitVcs, PushCheck, PushOutcome, PushRefusal, RefPush, Revision, Vcs, VcsError};
use crate::git_fixture::git_out;
use crate::test_repo::{git, init_repo, TempDir};

const PRE_RECEIVE: &str = "#!/bin/sh\nprintf 'first line\n\nwith cr\rafter cr\n  indented   \n'\nprintf 'on stderr\n' >&2\nprintf 'no newline at end'\nexit 1\n";
const MESSAGES: &[&str] = &["first line", "", "with cr", "after cr", "  indented", "on stderr", "no newline at end"];

fn setup(tmp: &TempDir, hook: Option<(&str, &str)>, names: &[&str]) -> (PathBuf, PathBuf, Vec<RefPush>) {
    let repo = init_repo(&tmp.join("repo"));
    let bare = tmp.join("remote.git");
    fs::create_dir_all(&bare).unwrap();
    git(&bare, &["init", "-q", "--bare"]);
    crate::test_repo::own_config(&bare);
    git(&repo, &["remote", "add", "origin", bare.to_str().unwrap()]);
    if let Some((name, script)) = hook {
        let path = bare.join("hooks").join(name);
        fs::write(&path, script).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let id = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    let pushes = names.iter().map(|name| RefPush {
        local: Some(id.clone()),
        remote_ref: format!("refs/heads/{name}"),
        check: PushCheck::MustNotExist,
    }).collect();
    (repo, bare, pushes)
}

#[test]
fn push_refs_with_messages_reports_remote_output() {
    type Case<'a> = (&'a str, Option<(&'a str, &'a str)>, &'a [&'a str], &'a [PushOutcome], &'a [&'a str]);
    let cases: &[Case<'_>] = &[
        ("pre-receive", Some(("pre-receive", PRE_RECEIVE)), &["declined"],
            &[PushOutcome::Refused(PushRefusal::HookDeclined)], MESSAGES),
        ("update", Some(("update", "#!/bin/sh\nif [ \"$1\" = refs/heads/declined ]; then echo 'declining ref'; exit 1; fi\n")),
            &["declined", "accepted"], &[PushOutcome::Refused(PushRefusal::HookDeclined), PushOutcome::Pushed],
            &["declining ref", "error: hook declined to update refs/heads/declined"]),
        ("post-receive", Some(("post-receive", "#!/bin/sh\necho 'accepted, thanks'\n")),
            &["accepted"], &[PushOutcome::Pushed], &["accepted, thanks"]),
        ("no hooks", None, &["accepted"], &[PushOutcome::Pushed], &[]),
        ("credentials", Some(("post-receive", "#!/bin/sh\necho 'https://u:p@h/r'\n")),
            &["accepted"], &[PushOutcome::Pushed], &["https://***@h/r"]),
    ];
    for (name, hook, names, outcomes, messages) in cases {
        let tmp = TempDir::new("push-messages");
        let (repo, _, pushes) = setup(&tmp, *hook, names);
        let report = Vcs::push_refs_with_messages(&GitVcs::default(), &repo, "origin", &pushes, None).unwrap();
        assert_eq!(report.outcomes, *outcomes, "{name} outcomes");
        assert_eq!(report.remote_messages, *messages, "{name} messages");
    }
    let tmp = TempDir::new("push-messages-legacy");
    let (repo, _, pushes) = setup(&tmp, Some(("pre-receive", PRE_RECEIVE)), &["declined"]);
    assert_eq!(Vcs::push_refs(&GitVcs::default(), &repo, "origin", &pushes, None),
        Ok(vec![PushOutcome::Refused(PushRefusal::HookDeclined)]));
}

#[test]
fn push_refs_atomic_with_messages_reports_pre_receive_decline() {
    let expected = vec![PushOutcome::Refused(PushRefusal::HookDeclined), PushOutcome::Refused(PushRefusal::HookDeclined)];
    let tmp = TempDir::new("push-atomic-messages");
    let (repo, _, pushes) = setup(&tmp, Some(("pre-receive", PRE_RECEIVE)), &["declined", "accepted"]);
    let report = Vcs::push_refs_atomic_with_messages(&GitVcs::default(), &repo, "origin", &pushes, None).unwrap();
    assert_eq!(report.outcomes, expected);
    assert_eq!(report.remote_messages, MESSAGES);
    let tmp = TempDir::new("push-atomic-legacy");
    let (repo, _, pushes) = setup(&tmp, Some(("pre-receive", PRE_RECEIVE)), &["declined", "accepted"]);
    assert_eq!(Vcs::push_refs_atomic(&GitVcs::default(), &repo, "origin", &pushes, None), Ok(expected));
}

#[test]
fn push_refs_with_messages_reports_reference_transaction_failure() {
    for legacy in [false, true] {
        let tmp = TempDir::new("push-guard-messages");
        let (repo, bare, pushes) = setup(&tmp, Some(("reference-transaction", "#!/bin/sh\nif [ \"$1\" = prepared ]; then echo 'guard refused' >&2; exit 1; fi\n")), &["declined"]);
        let result = if legacy {
            Vcs::push_refs(&GitVcs::default(), &repo, "origin", &pushes, None).map(|_| ())
        } else {
            Vcs::push_refs_with_messages(&GitVcs::default(), &repo, "origin", &pushes, None).map(|_| ())
        };
        let Err(VcsError::Failed(failure)) = result else { panic!("expected guard failure, legacy={legacy}") };
        assert_eq!(failure.exit_status, Some(128), "legacy={legacy}");
        assert!(failure.message.contains("guard refused"), "legacy={legacy}: {}", failure.message);
        assert_eq!(git_out(Path::new(&bare), &["for-each-ref", "--format=%(objectname)", "refs/heads/declined"]), "", "legacy={legacy}");
    }
}
