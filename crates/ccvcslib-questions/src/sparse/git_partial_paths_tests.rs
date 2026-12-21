// codechi:test zut
use super::git_partial_paths;
use ccvcslib_data::{GitEnvPolicy::Hook, VcsError, VcsFailure};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn partial_paths_requests_and_answers() {
    let cone = GitReply::Ok(b"a\nb\n".to_vec());
    let raw = GitReply::Ok(b"/*\n!/*/\n/a/\n/b/\n".to_vec());
    let modes = &["core.sparseCheckoutCone=true", "core.sparseCheckoutCone=false"][..];
    let whole = GitReply::Exit { status: Some(128), stderr: "this worktree is not sparse".into(), args: vec![], signal: None };
    for (replies, expected, switches) in [
        (vec![cone.clone(), raw.clone()], Ok(vec!["a".into(), "b".into()]), modes),
        (vec![GitReply::Ok(vec![]), raw], Ok(vec![]), modes),
        (vec![cone.clone(), cone.clone()], Err(VcsError::Failed("not cone mode".into())), modes),
        (vec![cone, GitReply::Unavailable], Err(VcsError::Unavailable), modes),
        (vec![whole], Err(VcsError::Failed(VcsFailure::new("this worktree is not sparse", Some(128)))), &modes[..1]),
        (vec![GitReply::NotAWorkingCopy], Err(VcsError::NotAWorkingCopy), &modes[..1]),
    ] {
        let run = ScriptedGitRun::new(replies.into_iter().map(|r| GitScripted::Reply(Ok(r))).collect());
        assert_eq!(git_partial_paths(&run, Hook, Path::new("repo")), expected);
        assert_eq!(run.asked().len(), switches.len());
        for (asked, &mode) in run.asked().into_iter().zip(switches) {
            let GitAsked::Reply(req) = asked else { panic!("{asked:?}") };
            assert_eq!(req.args, ["-c", "diff.autoRefreshIndex=false", "-c", mode, "sparse-checkout", "list"]);
            assert_eq!(req.limit, GitLimit::Bounded);
            assert_eq!(req.stdin, None);
        }
    }
}
