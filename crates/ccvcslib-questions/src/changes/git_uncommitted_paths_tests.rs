// codechi:test zut
use super::git_uncommitted_paths;
use ccvcslib_data::{GitEnvPolicy, VcsError, VcsFailure};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitFiles, ScriptedGitRun};
use std::path::Path;

#[test]
fn reads_status_before_looking_up_the_top() {
    for (reply, expected) in [
        (GitReply::Ok(vec![]), Ok(vec![])),
        (GitReply::Exit { status: Some(128), stderr: "fatal: not a git repository".into(), args: vec![], signal: None },
            Err(VcsError::NotAWorkingCopy)),
        (GitReply::Exit { status: Some(1), stderr: "bad index".into(), args: vec![], signal: None },
            Err(VcsError::Failed(VcsFailure::new("bad index", Some(1))))),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(reply.clone()))]);
        let files = ScriptedGitFiles::new(vec![], None);
        let dir = Path::new("sub");
        assert_eq!(git_uncommitted_paths(&run, &files, GitEnvPolicy::Hook, dir), expected, "{reply:?}");
        assert!(files.asked().is_empty());
        let calls = run.asked();
        let [GitAsked::Reply(request)] = calls.as_slice() else { panic!("{calls:?}") };
        assert_eq!(request.cwd, dir);
        assert_eq!(request.args, [
            "-c", "diff.autoRefreshIndex=false", "status", "--porcelain=v1", "-z", "--untracked-files=all",
            "--no-renames", "--", ".",
        ]);
        assert_eq!(request.stdin, None);
        assert_eq!(request.policy, GitEnvPolicy::Hook);
        assert_eq!(request.limit, GitLimit::Bounded);
        assert!(request.control.is_none());
        assert_eq!(request.env, [
            ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
            ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
            ("GIT_ADVICE".into(), Some("0".into())),
            ("GIT_NO_LAZY_FETCH".into(), Some("1".into())),
        ]);
    }
}
