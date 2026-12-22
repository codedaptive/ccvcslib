// codechi:test zut
use crate::git_revision_distance;
use ccvcslib_data::{GitEnvPolicy::Lifecycle, Revision, VcsError};
use ccvcslib_run_api::{GitAsked, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn git_revision_distance_requests_and_answers() {
    let dir = Path::new("repo");
    let (a, b) = ("abcd", "1234");
    let ask = |run: &ScriptedGitRun, left: &str, right: &str| {
        git_revision_distance(run, Lifecycle, dir, &Revision(left.into()), &Revision(right.into()))
    };
    let long = "abcdef0123456789abcdef0123456789abcdef0123456789abcdef01234567890";
    for (left, right) in [("--all", b), (a, "HEAD"), ("--all", a), ("abc", a), (long, a), (a, "abc"), (a, long)] {
        let run = ScriptedGitRun::new(vec![]);
        assert_eq!(ask(&run, left, right), Err(VcsError::Failed("not a revision id".into())));
        assert!(run.asked().is_empty());
    }
    let exit = |code| GitReply::Exit { status: Some(code), stderr: "unknown".into(), args: vec![], signal: None };
    for (reply, expected) in [
        (GitReply::Ok(b"17\n".to_vec()), Ok(17)),
        (exit(128), Err(Some(128))),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(reply))]);
        let answer = ask(&run, a, b);
        assert_eq!(answer.map_err(|e| match e { VcsError::Failed(f) => f.exit_status, _ => panic!() }), expected);
        let [GitAsked::Reply(req)] = &run.asked()[..] else { panic!() };
        assert_eq!(req.args, ["-c", "diff.autoRefreshIndex=false", "rev-list", "--count", "abcd...1234"]);
    }
}
