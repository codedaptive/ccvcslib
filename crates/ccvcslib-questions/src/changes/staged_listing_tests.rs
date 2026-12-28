// codechi:test zut
use super::staged_listing;
use ccvcslib_data::{GitEnvPolicy::Hook, VcsError};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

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
fn staged_listing_retries_without_recursion() {
    let first = &["-c", "diff.autoRefreshIndex=false", "ls-files", "-z", "-s", "-t", "--recurse-submodules"][..];
    let retry = &["-c", "diff.autoRefreshIndex=false", "ls-files", "-z", "-s", "-t"][..];
    for (replies, args, expected) in [
        (vec![GitReply::Ok(b"x\0".to_vec())], vec![first], Ok(b"x\0".to_vec())),
        (vec![GitReply::Ok(b"caf\xff\0".to_vec())], vec![first], Ok(b"caf\xff\0".to_vec())),
        (vec![outside(), GitReply::Ok(b"y\0".to_vec())], vec![first, retry], Ok(b"y\0".to_vec())),
        (vec![outside(), GitReply::Ok(b"caf\xe9\0".to_vec())], vec![first, retry], Ok(b"caf\xe9\0".to_vec())),
        (vec![outside(), GitReply::Unavailable], vec![first, retry], Err(VcsError::Unavailable)),
    ] {
        let run = script(replies);
        assert_eq!(staged_listing(&run, Hook, Path::new("repo")), expected);
        check(&run, &args, GitLimit::Bounded);
    }
}
