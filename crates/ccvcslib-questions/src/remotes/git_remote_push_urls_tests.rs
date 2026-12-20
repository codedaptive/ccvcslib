// codechi:test zut
use super::check_request;
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;
use crate::git_remote_push_urls;
use ccvcslib_data::{GitEnvPolicy::Lifecycle, VcsError, VcsFailure};

#[test]
fn git_remote_push_urls_contract() {
    let dir = Path::new("repo");
    for remote in ["", "-x", "a\0b"] {
        let run = ScriptedGitRun::new(vec![]);
        assert_eq!(git_remote_push_urls(&run, Lifecycle, dir, remote),
            Err(VcsError::Failed("not a usable remote name".into())), "{remote:?}");
        assert!(run.asked().is_empty(), "{remote:?}");
    }
    let unknown = GitReply::Exit { status: Some(2), stderr: "unknown".into(), signal: None, args: vec![] };
    for (case, reply, answer) in [
        ("resolved", GitReply::Ok(b"ssh://b/r\n/path/a\n".to_vec()), Ok(vec!["ssh://b/r".into(), "/path/a".into()])),
        ("no URL", GitReply::Ok(b"origin\n".to_vec()), Ok(vec!["origin".into()])),
        ("unknown", unknown, Err(VcsError::Failed(VcsFailure::new("unknown", Some(2))))),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(reply))]);
        assert_eq!(git_remote_push_urls(&run, Lifecycle, dir, "origin"), answer, "{case}");
        let [GitAsked::Reply(req)] = &run.asked()[..] else { panic!("{case}") };
        check_request(case, req, &["-c", "diff.autoRefreshIndex=false", "remote", "get-url", "--push", "--all",
            "--end-of-options", "origin"], GitLimit::Bounded, Some(("GIT_NO_LAZY_FETCH", "1")));
    }
}
