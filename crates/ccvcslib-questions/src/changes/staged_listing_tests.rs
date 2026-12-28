// codechi:test zut
use super::staged_listing;
use ccvcslib_data::{GitEnvPolicy::Hook, VcsError, VcsFailure};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitFiles, ScriptedGitRun};
use std::path::Path;
#[cfg(unix)]
use std::{ffi::OsStr, os::unix::ffi::OsStrExt};

pub(super) fn script(replies: Vec<GitReply>) -> ScriptedGitRun {
    ScriptedGitRun::new(replies.into_iter().map(|reply| GitScripted::Reply(Ok(reply))).collect())
}

pub(super) fn outside() -> GitReply {
    GitReply::Exit { status: Some(128), stderr: "fatal: not a git repository".into(), args: vec![], signal: None }
}

pub(super) fn check(run: &ScriptedGitRun, args: &[&[&str]], limit: GitLimit) {
    let asked = run.asked();
    assert_eq!(asked.len(), args.len());
    for (call, expected) in asked.iter().zip(args) {
        let GitAsked::Reply(req) = call else { panic!("expected reply") };
        assert_eq!(req.cwd, Path::new("repo"));
        assert_eq!(req.policy, Hook);
        assert_eq!(req.args, *expected);
        assert_eq!(req.limit, limit);
        assert_eq!(req.stdin, None);
        assert!(req.control.is_none());
        assert_eq!(req.env, [
            ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
            ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
            ("GIT_ADVICE".into(), Some("0".into())),
            ("GIT_NO_LAZY_FETCH".into(), Some("1".into())),
        ]);
    }
}

#[test]
fn staged_listing_is_one_recursive_run_with_no_fallback() {
    let first = &["-c", "diff.autoRefreshIndex=false", "ls-files", "-z", "-s", "-t", "--recurse-submodules"][..];
    let plain = &["-c", "diff.autoRefreshIndex=false", "ls-files", "-z", "-s", "-t"][..];
    let failed = GitReply::Exit { status: Some(128), stderr: "fatal: bad submodule".into(), args: vec![], signal: None };
    let files = ScriptedGitFiles::new(vec![], None);
    let entry = GitReply::Ok(b"H 100644 abcd 0\tx\0".to_vec());
    for (replies, args, expected) in [
        (vec![entry.clone(), GitReply::Ok(vec![])], vec![first, plain], Ok(vec![("x".into(), false, false)])),
        #[cfg(unix)]
        (vec![GitReply::Ok(b"S 160000 abcd 0\tcaf\xff\0".to_vec()); 2], vec![first, plain],
            Ok(vec![(OsStr::from_bytes(b"caf\xff").into(), true, true)])),
        (vec![entry, outside()], vec![first, plain], Err(VcsError::NotAWorkingCopy)),
        (vec![outside(), GitReply::Ok(b"y\0".to_vec())], vec![first], Err(VcsError::NotAWorkingCopy)),
        (vec![failed, GitReply::Ok(b"y\0".to_vec())], vec![first], Err(VcsError::Failed(VcsFailure::new("fatal: bad submodule", Some(128))))),
        (vec![GitReply::Unavailable, GitReply::Ok(b"y\0".to_vec())], vec![first], Err(VcsError::Unavailable)),
    ] {
        let run = script(replies);
        assert_eq!(staged_listing(&run, &files, Hook, Path::new("repo")), expected);
        check(&run, &args, GitLimit::Bounded);
    }
}
