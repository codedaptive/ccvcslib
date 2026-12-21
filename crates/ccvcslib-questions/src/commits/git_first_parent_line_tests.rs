// codechi:test zut
use crate::git_first_parent_line;
use ccvcslib_data::{GitEnvPolicy::Lifecycle, Revision, VcsError};
use ccvcslib_run_api::{GitAsked, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn git_first_parent_line_requests_and_answers() {
    let dir = Path::new("repo");
    let (a, b) = ("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb");
    let ask = |run: &ScriptedGitRun, left: &str, right: &str| {
        git_first_parent_line(run, Lifecycle, dir, &Revision(left.into()), &Revision(right.into()))
    };
    let full = "a".repeat(64);
    for (left, right) in [
        ("abcd", b), (a, "1234"), ("abcd", &full), ("--exclude-first-parent-only", &full),
        (&"a".repeat(39), &full), (&full, "abcd"), (&full, "HEAD"), (&full, &"a".repeat(65)), (&full, ""),
    ] {
        let run = ScriptedGitRun::new(vec![]);
        assert_eq!(ask(&run, left, right), Err(VcsError::Failed("not a revision id".into())));
        assert!(run.asked().is_empty());
    }
    let c = "cccccccccccccccccccccccccccccccccccccccc";
    let exit = |code| GitReply::Exit { status: Some(code), stderr: "unknown".into(), args: vec![], signal: None };
    for (reply, expected) in [
        (GitReply::Ok(format!("{c}\n{b}\n").into_bytes()), Ok(vec![Revision(c.into()), Revision(b.into())])),
        (GitReply::Ok(vec![]), Ok(vec![])),
        (exit(128), Err(Some(128))),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(reply))]);
        let answer = ask(&run, a, b);
        assert_eq!(answer.map_err(|e| match e { VcsError::Failed(f) => f.exit_status, _ => panic!() }), expected);
        let [GitAsked::Reply(req)] = &run.asked()[..] else { panic!() };
        assert_eq!(req.args, ["-c", "diff.autoRefreshIndex=false", "rev-list", "--first-parent", "--reverse", "--end-of-options", b, "^aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"]);
    }
}
