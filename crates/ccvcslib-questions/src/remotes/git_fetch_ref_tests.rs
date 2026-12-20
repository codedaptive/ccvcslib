// codechi:test zut
use super::check_request;
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;
use crate::git_fetch_ref;
use ccvcslib_data::{FetchOutcome, GitEnvPolicy::Lifecycle, VcsError, VcsFailure};

#[test]
fn git_fetch_ref_contract() {
    let dir = Path::new("repo");
    for (remote, src, dst) in [("", "refs/heads/a", "refs/heads/b"), ("-x", "refs/heads/a", "refs/heads/b"),
        ("a\0b", "refs/heads/a", "refs/heads/b"), ("origin", "a", "refs/heads/b"), ("origin", "refs/heads/a", "b")] {
        let run = ScriptedGitRun::new(vec![]);
        let result = git_fetch_ref(&run, Lifecycle, dir, remote, src, dst);
        let error = if remote == "origin" { "not a full ref name" } else { "not a usable remote name" };
        assert_eq!(result, Err(VcsError::Failed(error.into())), "{remote:?} {src} {dst}");
        assert!(run.asked().is_empty(), "{remote:?} {src} {dst}");
    }
    let exit = |stderr: &str| GitReply::Exit { status: Some(128), stderr: stderr.into(), signal: None, args: vec![] };
    for (case, reply, answer) in [
        ("forced", GitReply::Ok(vec![]), Ok(FetchOutcome::Fetched)),
        ("absent", exit("fatal: couldn't find remote ref refs/heads/a\n"), Ok(FetchOutcome::MissingSource)),
        ("unknown", exit("unknown"), Err(VcsError::Failed(VcsFailure::new("unknown", Some(128))))),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::LockPaths(Ok(vec!["b.lock".into()])),
            GitScripted::LocksLeft(vec![]), GitScripted::Reply(Ok(reply))]);
        assert_eq!(git_fetch_ref(&run, Lifecycle, dir, "origin", "refs/heads/a", "refs/heads/b"), answer, "{case}");
        let [GitAsked::LockPaths(paths), GitAsked::LocksLeftAfter(locks), GitAsked::Reply(req)] = &run.asked()[..]
            else { panic!("{case}") };
        assert_eq!((paths.dir.as_path(), paths.policy), (dir, Lifecycle), "{case}");
        assert_eq!(paths.refs, ["refs/heads/b"], "{case}");
        assert!(paths.shallow && !paths.index && !paths.config && !paths.config_worktree && paths.control.is_none(), "{case}");
        assert_eq!(locks, &[Path::new("b.lock")], "{case}");
        check_request(case, req, &["fetch", "--no-tags", "--no-write-fetch-head", "--no-recurse-submodules",
            "--no-auto-maintenance", "--no-prune", "--no-write-commit-graph", "--refmap=", "--end-of-options",
            "origin", "+refs/heads/a:refs/heads/b"], GitLimit::Unlimited, None);
    }
}
