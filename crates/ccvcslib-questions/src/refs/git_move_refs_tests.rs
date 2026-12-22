// codechi:test zut
use crate::git_move_refs;
use ccvcslib_data::{Expected, GitEnvPolicy, MoveRefsOutcome::{Moved, Stale}, OperationLabel, RefMove, Revision, VcsError};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn git_move_refs_requests_and_answers() {
    let dir = Path::new("repo");
    let policy = GitEnvPolicy::Hook;
    let create = RefMove {
        name: "refs/heads/a".into(),
        expected: Expected::MustNotExist,
        new: Some(Revision("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into())),
    };
    let bad_label = OperationLabel { name: "PATH".into(), value: "/tmp".into() };
    let named = |name: &str| RefMove { name: name.into(), ..create.clone() };
    let failed = |why: &str| Err(VcsError::Failed(why.into()));
    for (moves, label, expected) in [
        (vec![], None, Ok(Moved)),
        (vec![], Some(&bad_label), Ok(Moved)),
        (vec![create.clone()], Some(&bad_label), failed("label not allowed")),
        (vec![named("main")], Some(&bad_label), failed("label not allowed")),
        (vec![named("main")], None, failed("not a full ref name")),
        (vec![named("refs/a\0")], None, failed(r#"ref name holds a NUL or line break: "refs/a\0""#)),
        (vec![named("refs/a\n")], None, failed(r#"ref name holds a NUL or line break: "refs/a\n""#)),
        (vec![named("refs/a\r")], None, failed(r#"ref name holds a NUL or line break: "refs/a\r""#)),
        (vec![create.clone(), create.clone()], None, failed("ref given twice: refs/heads/a")),
        (vec![RefMove { new: None, ..create.clone() }], None, failed("nothing to delete: refs/heads/a must not exist")),
        (vec![RefMove { new: Some(Revision("abcd".into())), ..create.clone() }], None, failed("not a revision id")),
        (vec![RefMove { expected: Expected::At(Revision("bad".into())), ..create.clone() }], None, failed("not a revision id")),
    ] {
        let run = ScriptedGitRun::new(vec![]);
        assert_eq!(git_move_refs(&run, policy, dir, &moves, label), expected, "{moves:?}");
        assert!(run.asked().is_empty());
    }
    let old = Expected::At(Revision("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".into()));
    let moves = [
        create.clone(),
        RefMove { expected: old.clone(), ..named("refs/heads/b") },
        RefMove { name: "refs/heads/c".into(), expected: old, new: None },
    ];
    let label = OperationLabel { name: "ACTION".into(), value: "publish".into() };
    let mut killed = ccvcslib_data::VcsFailure::new("killed", None);
    killed.signal = Some(9);
    let refused = |why: &str| GitReply::Exit { status: Some(128), stderr: why.into(), args: vec![], signal: None };
    let absent = refused("fatal: 'refs/heads/a' - not a valid ref\n");
    let b = GitReply::Ok(b"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb refs/heads/b\n".to_vec());
    let c = GitReply::Ok(b"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb refs/heads/c\n".to_vec());
    for (reply, operation, expected, reads) in [
        (GitReply::Ok(vec![]), Some(&label), Ok(Moved), vec![]),
        (GitReply::Ok(vec![]), None, Ok(Moved), vec![]),
        (GitReply::Unavailable, None, Err(VcsError::Unavailable), vec![]),
        (GitReply::Failed("unknown exit".into()), None, failed("unknown exit"), vec![]),
        (
            GitReply::Exit { status: None, stderr: "killed\n".into(), args: vec![], signal: Some(9) },
            None,
            Err(VcsError::Failed(killed)), vec![],
        ),
        (
            GitReply::Exit { status: Some(128), stderr: "not a git repository".into(), args: vec![], signal: None },
            None,
            Err(VcsError::NotAWorkingCopy), vec![],
        ),
        (
            refused("transaction refused\n"), None, Ok(Stale { name: "refs/heads/b".into() }),
            vec![absent.clone(), GitReply::Ok(b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa refs/heads/b\n".to_vec())],
        ),
        (
            refused("hook-refused\n"), None, Err(VcsError::Failed(ccvcslib_data::VcsFailure::new("hook-refused", Some(128)))),
            vec![absent, b, c],
        ),
    ] {
        let mut script = vec![
            GitScripted::LockPaths(Ok(vec!["a.lock".into(), "packed-refs.lock".into()])),
            GitScripted::LocksLeft(vec![]),
            GitScripted::Reply(Ok(reply)),
        ];
        let count = reads.len();
        script.extend(reads.into_iter().map(|read| GitScripted::Reply(Ok(read))));
        let run = ScriptedGitRun::new(script);
        assert_eq!(git_move_refs(&run, policy, dir, &moves, operation), expected);
        let asked = run.asked();
        let [GitAsked::LockPaths(paths), GitAsked::LocksLeftAfter(locks), GitAsked::Reply(req), back @ ..] = asked.as_slice()
        else { panic!("{asked:?}") };
        assert_eq!(paths.dir, dir);
        assert_eq!(paths.policy, policy);
        assert_eq!(paths.refs, ["refs/heads/a", "refs/heads/b", "refs/heads/c"]);
        assert!(!paths.index && !paths.shallow && !paths.config && !paths.config_worktree);
        assert!(paths.control.is_none() && req.control.is_none());
        assert_eq!(locks, &[Path::new("a.lock"), Path::new("packed-refs.lock")]);
        assert_eq!(req.cwd, dir);
        assert_eq!(req.policy, policy);
        assert_eq!(req.args, ["update-ref", "--stdin", "-z"]);
        assert_eq!(req.limit, GitLimit::Unlimited);
        assert_eq!(req.stdin.as_deref(), Some(concat!(
            "create refs/heads/a\0aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\0",
            "update refs/heads/b\0aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\0bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\0",
            "delete refs/heads/c\0bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\0",
        ).as_bytes()));
        let mut env = vec![
            ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
            ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
            ("GIT_ADVICE".into(), Some("0".into())),
        ];
        assert_eq!(back.len(), count);
        for (call, name) in back.iter().zip(["refs/heads/a", "refs/heads/b", "refs/heads/c"]) {
            let GitAsked::Reply(read) = call else { panic!("{call:?}") };
            assert_eq!(read.args, ["-c", "diff.autoRefreshIndex=false", "show-ref", "--verify", "--end-of-options", name]);
            assert_eq!(read.cwd, dir);
            assert_eq!(read.policy, policy);
            assert_eq!(read.env, env);
            assert_eq!(read.limit, GitLimit::Bounded);
            assert!(read.stdin.is_none() && read.control.is_none());
        }
        if operation.is_some() {
            env.push(("ACTION".into(), Some("publish".into())));
        }
        assert_eq!(req.env, env);
    }
}
