// codechi:test zut
use crate::is_partial_copy;
use ccvcslib_data::{GitEnvPolicy, VcsError, VcsFailure};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn is_partial_copy_reads_the_sparse_setting() {
    let exit = |code| GitReply::Exit { status: Some(code), stderr: "bad key\n".into(), args: vec![], signal: None };
    for (reply, expected) in [
        (GitReply::Ok(b" true\n".to_vec()), Ok(true)),
        (GitReply::Ok(b"false\n".to_vec()), Ok(false)),
        (exit(1), Ok(false)),
        (exit(2), Err(VcsError::Failed(VcsFailure::new("bad key", Some(2))))),
        (GitReply::Unavailable, Err(VcsError::Unavailable)),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(reply))]);
        let dir = Path::new("repo");
        let env = [("GIT_INDEX_FILE", Some("index"))];
        assert_eq!(is_partial_copy(&run, GitEnvPolicy::Hook, dir, &env, &["-c", "a.b=c"], GitLimit::Unlimited), expected);
        let [GitAsked::Reply(req)] = &run.asked()[..] else { panic!() };
        assert_eq!(req.cwd, dir);
        assert_eq!(req.policy, GitEnvPolicy::Hook);
        assert_eq!(req.env, [("GIT_INDEX_FILE".into(), Some("index".into()))]);
        assert_eq!(req.args, ["-c", "a.b=c", "-c", "diff.autoRefreshIndex=false", "config", "--type=bool", "--get", "core.sparseCheckout"]);
        assert_eq!(req.limit, GitLimit::Unlimited);
        assert!(req.stdin.is_none() && req.control.is_none());
    }
}
