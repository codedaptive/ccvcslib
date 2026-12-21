// codechi:test zut
use super::git_is_valid_ref_name;
use ccvcslib_data::{GitEnvPolicy::Hook, VcsFailure, VcsError};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn is_valid_ref_name_requests_and_answers() {
    let dir = Path::new("repo");
    let idle = ScriptedGitRun::new(vec![]);
    for name in ["", "main", "--help", "heads/main", "-refs/heads/x", "--normalize", "refs/heads/a\0b"] {
        assert_eq!(git_is_valid_ref_name(&idle, Hook, dir, name), Ok(false), "{name:?}");
        assert!(idle.asked().is_empty());
    }
    for (reply, expected) in [
        (GitReply::Ok(vec![]), Ok(true)),
        (GitReply::Exit { status: Some(1), stderr: String::new(), args: vec![], signal: None }, Ok(false)),
        (GitReply::Exit { status: Some(2), stderr: "bad".into(), args: vec![], signal: None },
            Err(VcsError::Failed(VcsFailure::new("bad", Some(2))))),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(reply))]);
        assert_eq!(git_is_valid_ref_name(&run, Hook, dir, "refs/heads/a"), expected);
        let asked = run.asked();
        let [GitAsked::Reply(req)] = asked.as_slice() else { panic!("{asked:?}") };
        assert_eq!(req.args, ["-c", "diff.autoRefreshIndex=false", "check-ref-format", "refs/heads/a"]);
        assert_eq!(req.cwd, dir);
        assert_eq!(req.policy, Hook);
        assert_eq!(req.limit, GitLimit::Bounded);
        assert_eq!(req.stdin, None);
    }
}
