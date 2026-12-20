// codechi:test zut
use crate::git_merge_base;
use ccvcslib_data::{GitEnvPolicy::Lifecycle, Revision, VcsError};
use ccvcslib_run_api::{GitAsked, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn git_merge_base_requests_and_answers() {
    let dir = Path::new("repo");
    let (a, b) = ("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb");
    let ask = |run: &ScriptedGitRun, left: &str, right: &str| {
        git_merge_base(run, Lifecycle, dir, &Revision(left.into()), &Revision(right.into()))
    };
    for (left, right) in [
        ("abcd", b), (a, "1234"), ("abcd", a), ("--all", a), (&"a".repeat(41), a),
        (a, "abcd"), (a, "HEAD"), (a, "--octopus"), (a, ""),
    ] {
        let run = ScriptedGitRun::new(vec![]);
        assert_eq!(ask(&run, left, right), Err(VcsError::Failed("not a revision id".into())));
        assert!(run.asked().is_empty());
    }
    let c = "cccccccccccccccccccccccccccccccccccccccc";
    let exit = |code| GitReply::Exit { status: Some(code), stderr: "unknown".into(), args: vec![], signal: None };
    for (reply, expected) in [
        (GitReply::Ok(format!("{c}\n").into_bytes()), Ok(Some(Revision(c.into())))),
        (exit(1), Ok(None)),
        (exit(128), Err(Some(128))),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(reply))]);
        let answer = ask(&run, a, b);
        assert_eq!(answer.map_err(|e| match e { VcsError::Failed(f) => f.exit_status, _ => panic!() }), expected);
        let [GitAsked::Reply(req)] = &run.asked()[..] else { panic!() };
        assert_eq!(req.args, ["-c", "diff.autoRefreshIndex=false", "merge-base", "--end-of-options", a, b]);
    }
}
