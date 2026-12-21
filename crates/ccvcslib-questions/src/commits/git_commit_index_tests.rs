// codechi:test zut
use crate::git_commit_index;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError, VcsFailure};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun, scripted_output};
use std::path::Path;

#[test]
fn git_commit_index_requests_and_answers() {
    let dir = Path::new("repo");
    let policy = GitEnvPolicy::Hook;
    for (name, email, message) in [
        ("", "a@b", "m"),
        ("n", "", "m"),
        ("n\nx", "a@b", "m"),
        ("n", "a\nb", "m"),
        ("n\rx", "a@b", "m"),
        ("n", "a\rb", "m"),
        ("n\0x", "a@b", "m"),
        ("n", "a\0b", "m"),
        ("n", "a@b", "m\0"),
    ] {
        let run = ScriptedGitRun::new(vec![]);
        let answer = git_commit_index(&run, policy, dir, name, email, message);
        assert!(matches!(answer, Err(VcsError::Failed(_))), "{name:?} {email:?} {message:?}: {answer:?}");
        assert!(run.asked().is_empty());
    }
    let hooks = if cfg!(windows) { "core.hooksPath=NUL" } else { "core.hooksPath=/dev/null" };
    let args = ["-c", "commit.gpgsign=false", "-c", hooks, "commit", "-q", "--no-verify", "--allow-empty", "-m", "m\nx"];
    let stored = [
        ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
        ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
        ("GIT_ADVICE".into(), Some("0".into())),
    ];
    let check_read = |call: &GitAsked, command: &[&str]| {
        let GitAsked::Reply(read) = call else { panic!("{call:?}") };
        assert_eq!(read.cwd, dir);
        assert_eq!(read.policy, policy);
        assert_eq!(read.args, command);
        assert_eq!(read.env, stored);
        assert_eq!(read.limit, GitLimit::Bounded);
        assert!(read.control.is_none() && read.stdin.is_none());
    };
    let exit = |code| GitReply::Exit { status: Some(code), stderr: "refused\n".into(), args: vec![], signal: None };
    let mut failure = VcsFailure::new("out\nerr", Some(7));
    failure.args = args.map(String::from).to_vec();
    for (branch, refs, output, expected) in [
        (None, vec!["HEAD"], Some(Ok(scripted_output(0, b"", b""))), Ok(Revision("a".repeat(40)))),
        (None, vec!["HEAD"], Some(Ok(scripted_output(7, b"out\n", b"err\n"))), Err(VcsError::Failed(failure))),
        (None, vec!["HEAD"], Some(Err(VcsError::Failed("start".into()))), Err(VcsError::Failed("start".into()))),
        (None, vec!["HEAD"], Some(Err(VcsError::Failed("wait".into()))), Err(VcsError::Failed("wait".into()))),
        (
            Some(GitReply::Ok(b"refs/heads/main\n".to_vec())),
            vec!["HEAD", "refs/heads/main"],
            Some(Err(VcsError::Unavailable)),
            Err(VcsError::Unavailable),
        ),
        (
            Some(exit(1)), vec!["HEAD"],
            Some(Ok(scripted_output(128, b"", b"fatal: not a git repository"))), Err(VcsError::NotAWorkingCopy),
        ),
        (Some(exit(2)), vec![], None, Err(VcsError::Failed(VcsFailure::new("refused", Some(2))))),
        (Some(GitReply::Unavailable), vec![], None, Err(VcsError::Unavailable)),
        (Some(GitReply::Ok(vec![0xff])), vec![], None, Err(VcsError::Failed("answer is not UTF-8".into()))),
        (Some(GitReply::Ok(vec![b'\n'])), vec![], None, Err(VcsError::Failed("empty answer".into()))),
    ] {
        let armed = branch.is_some();
        let mut script = vec![GitScripted::Armed(armed)];
        if let Some(reply) = branch {
            script.push(GitScripted::Reply(Ok(reply)));
        }
        if let Some(answer) = output {
            script.extend([
                GitScripted::LockPaths(Ok(vec!["index.lock".into(), "HEAD.lock".into()])),
                GitScripted::LocksLeft(vec![]),
                GitScripted::Output(answer),
            ]);
        }
        if expected.is_ok() {
            script.push(GitScripted::Reply(Ok(GitReply::Ok(b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n".to_vec()))));
        }
        let run = ScriptedGitRun::new(script);
        assert_eq!(git_commit_index(&run, policy, dir, "n", "a@b", "m\nx"), expected);
        let asked = run.asked();
        let mut calls = asked.iter();
        assert!(matches!(calls.next(), Some(GitAsked::Armed)));
        if armed {
            check_read(calls.next().unwrap(), &["-c", "diff.autoRefreshIndex=false", "symbolic-ref", "-q", "HEAD"]);
        }
        if refs.is_empty() {
            assert!(calls.next().is_none());
            continue;
        }
        let [GitAsked::LockPaths(paths), GitAsked::LocksLeftAfter(locks), GitAsked::Output(req), back @ ..] = calls.as_slice()
        else { panic!("{asked:?}") };
        if expected.is_ok() {
            assert_eq!(back.len(), 1);
            check_read(&back[0], &["-c", "diff.autoRefreshIndex=false", "rev-parse", "HEAD"]);
        } else {
            assert!(back.is_empty());
        }
        assert_eq!(paths.dir, dir);
        assert_eq!(paths.policy, policy);
        assert_eq!(paths.refs, refs);
        assert!(paths.index && !paths.shallow && !paths.config && !paths.config_worktree);
        assert!(paths.control.is_none() && req.control.is_none());
        assert_eq!(locks, &[Path::new("index.lock"), Path::new("HEAD.lock")]);
        assert_eq!(req.cwd, dir);
        assert_eq!(req.policy, policy);
        assert_eq!(req.args, args);
        assert_eq!(req.limit, GitLimit::Unlimited);
        assert_eq!(req.stdin, None);
        assert_eq!(req.env[..3], stored);
        assert_eq!(req.env[3..], [
            ("GIT_AUTHOR_NAME".into(), Some("n".into())),
            ("GIT_AUTHOR_EMAIL".into(), Some("a@b".into())),
            ("GIT_AUTHOR_DATE".into(), None),
            ("GIT_COMMITTER_NAME".into(), Some("n".into())),
            ("GIT_COMMITTER_EMAIL".into(), Some("a@b".into())),
            ("GIT_COMMITTER_DATE".into(), None),
        ]);
    }
}
