// codechi:test zut
use super::git_resolve_revision;
use ccvcslib_data::{GitEnvPolicy::Hook, Revision, VcsError};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn resolve_revision_peels_only_non_options() {
    let run = ScriptedGitRun::new(vec![]);
    assert_eq!(git_resolve_revision(&run, Hook, Path::new("repo"), "--help"), Ok(None));
    assert!(run.asked().is_empty());
    let exit = |code| GitReply::Exit { status: Some(code), stderr: "not a git repository".into(), args: vec![], signal: None };
    for (reply, expected) in [
        (GitReply::Ok(b"abcd\n".to_vec()), Ok(Some(Revision("abcd".into())))),
        (exit(1), Ok(None)),
        (exit(128), Err(VcsError::NotAWorkingCopy)),
        (GitReply::Ok(vec![]), Err(VcsError::Failed("empty answer".into()))),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(reply))]);
        assert_eq!(git_resolve_revision(&run, Hook, Path::new("repo"), "v1"), expected);
        let [GitAsked::Reply(req)] = &run.asked()[..] else { panic!("expected one reply") };
        assert_eq!(req.args, ["-c", "diff.autoRefreshIndex=false", "-c", "core.quotePath=false",
            "rev-parse", "--verify", "--quiet", "v1^{commit}"]);
        assert_eq!(req.limit, GitLimit::Bounded);
        assert_eq!(req.stdin, None);
        assert_eq!(req.env, [
            ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
            ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
            ("GIT_ADVICE".into(), Some("0".into())),
            ("GIT_NO_LAZY_FETCH".into(), Some("1".into())),
        ]);
    }
}
