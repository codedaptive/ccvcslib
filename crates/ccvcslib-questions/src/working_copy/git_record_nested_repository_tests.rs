// codechi:test zut
use crate::git_record_nested_repository;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError, VcsFailure};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn git_record_nested_repository_requests_and_answers() {
    let dir = Path::new("repo");
    let policy = GitEnvPolicy::Hook;
    let id = Revision("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into());
    for (path, revision, reason) in [
        ("pin", Revision(String::new()), "not a revision id"),
        ("pin", Revision("HEAD".into()), "not a revision id"),
        ("pin", Revision("abcdg".into()), "not a revision id"),
        ("pin", Revision("--all".into()), "not a revision id"),
        ("", Revision("HEAD".into()), "not a revision id"),
        ("", id.clone(), "empty nested repository path"),
    ] {
        let run = ScriptedGitRun::new(vec![]);
        assert_eq!(git_record_nested_repository(&run, policy, dir, path, &revision), Err(VcsError::Failed(reason.into())));
        assert!(run.asked().is_empty(), "{reason}");
    }
    let args = [
        "-c", "core.autocrlf=false", "update-index", "--add", "--cacheinfo",
        "160000,aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,-pin,one",
    ];
    for (reply, expected) in [
        (GitReply::Ok(b"ignored".to_vec()), Ok(())),
        (GitReply::Unavailable, Err(VcsError::Unavailable)),
        (GitReply::Failed("cannot start".into()), Err(VcsError::Failed("cannot start".into()))),
        (
            GitReply::Exit { status: Some(128), stderr: "fatal: not a git repository".into(), args: vec![], signal: None },
            Err(VcsError::NotAWorkingCopy),
        ),
        (
            GitReply::Exit { status: Some(2), stderr: "locked\n".into(), args: vec![], signal: None },
            Err(VcsError::Failed(VcsFailure::new("locked", Some(2)))),
        ),
    ] {
        let run = ScriptedGitRun::new(vec![
            GitScripted::LockPaths(Ok(vec!["index.lock".into()])),
            GitScripted::LocksLeft(vec![]),
            GitScripted::Reply(Ok(reply)),
        ]);
        assert_eq!(git_record_nested_repository(&run, policy, dir, "-pin,one", &id), expected);
        let asked = run.asked();
        let [GitAsked::LockPaths(paths), GitAsked::LocksLeftAfter(locks), GitAsked::Reply(req)] = asked.as_slice()
        else { panic!("{asked:?}") };
        assert_eq!(paths.dir, dir);
        assert_eq!(paths.policy, policy);
        assert!(paths.index && paths.refs.is_empty() && !paths.shallow && !paths.config && !paths.config_worktree);
        assert!(paths.control.is_none() && req.control.is_none());
        assert_eq!(locks, &[Path::new("index.lock")]);
        assert_eq!(req.cwd, dir);
        assert_eq!(req.policy, policy);
        assert_eq!(req.args, args);
        assert_eq!(req.limit, GitLimit::Unlimited);
        assert_eq!(req.stdin, None);
        assert_eq!(req.env, [
            ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
            ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
            ("GIT_ADVICE".into(), Some("0".into())),
        ]);
    }
}
