// codechi:test zut
use crate::git_common_ancestor;
use ccvcslib_data::{GitEnvPolicy::Lifecycle, Revision, VcsError};
use ccvcslib_run_api::{GitAsked, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn git_common_ancestor_requests_and_answers() {
    let dir = Path::new("repo");
    let run = ScriptedGitRun::new(vec![]);
    assert_eq!(git_common_ancestor(&run, Lifecycle, dir, "--all"), Ok(None));
    assert!(run.asked().is_empty());
    let c = "cccccccccccccccccccccccccccccccccccccccc";
    let exit = |code| GitReply::Exit { status: Some(code), stderr: "unknown".into(), args: vec![], signal: None };
    for (reply, expected) in [
        (GitReply::Ok(format!("{c}\n").into_bytes()), Ok(Some(Revision(c.into())))),
        (exit(1), Ok(None)),
        (exit(128), Err(Some(128))),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(reply))]);
        let answer = git_common_ancestor(&run, Lifecycle, dir, "topic");
        assert_eq!(answer.map_err(|e| match e { VcsError::Failed(f) => f.exit_status, _ => panic!() }), expected);
        let [GitAsked::Reply(req)] = &run.asked()[..] else { panic!() };
        assert_eq!(req.args, ["-c", "diff.autoRefreshIndex=false", "-c", "core.quotePath=false", "merge-base", "topic", "HEAD"]);
    }
}
