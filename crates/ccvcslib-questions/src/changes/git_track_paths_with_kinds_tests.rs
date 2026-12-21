// codechi:test zut
use crate::git_track_paths_with_kinds;
use ccvcslib_data::{GitEnvPolicy, RevisionEntryKind::*, VcsError, VcsFailure};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn git_track_paths_with_kinds_requests_and_answers() {
    let dir = Path::new("repo/sub");
    let policy = GitEnvPolicy::Hook;
    for (paths, expected) in [
        (vec![], Ok(())),
        (vec![("a\0b".into(), File)], Err(VcsError::Failed(r#"path contains NUL: "a\0b""#.into()))),
        (vec![("x".into(), ExecutableFile), ("a\0b".into(), Link)], Err(VcsError::Failed(r#"path contains NUL: "a\0b""#.into()))),
        (vec![("x".into(), ExecutableFile), ("d".into(), Folder)], Err(VcsError::Failed(r#""d" cannot be recorded as Folder"#.into()))),
    ] {
        let run = ScriptedGitRun::new(vec![]);
        assert_eq!(git_track_paths_with_kinds(&run, policy, dir, &paths), expected, "{paths:?}");
        assert!(run.asked().is_empty());
    }
    let paths = [
        ("[a]".into(), File), ("b*".into(), ExecutableFile), ("c".into(), Link), ("d".into(), NestedRepository),
    ];
    let ok = |bytes: &[u8]| GitReply::Ok(bytes.to_vec());
    let listing = ok(b"160000 D 0\td\x00100644 C 0\tc\x00100644 B 0\tb*\x00100755 A 0\t[a]\0");
    let refused = GitReply::Exit { status: Some(3), stderr: "denied\n".into(), args: vec![], signal: None };
    let failure = Err(VcsError::Failed(VcsFailure::new("denied", Some(3))));
    let prefix = ok(b"sub/\n");
    for (replies, expected) in [
        (vec![refused.clone()], failure.clone()),
        (vec![GitReply::Unavailable], Err(VcsError::Unavailable)),
        (vec![ok(b""), refused.clone()], failure.clone()),
        (vec![ok(b""), prefix.clone(), refused.clone()], failure.clone()),
        (vec![ok(b""), prefix.clone(), ok(b"bad")], Err(VcsError::Failed("the index record bad has no tab".into()))),
        (
            vec![ok(b""), prefix.clone(), ok(b"")],
            Err(VcsError::Failed(r#""[a]" is not in the index after it was added"#.into())),
        ),
        (
            vec![ok(b""), prefix.clone(), ok(b"160000 A 0\t[a]\0")],
            Err(VcsError::Failed(r#""[a]" is recorded with mode 160000 and cannot be recorded as File"#.into())),
        ),
        (
            vec![ok(b""), prefix.clone(), ok(b"100644 A 0\t[a]\x00100644 B 0\tb*\x00100644 C 0\tc\x00100644 D 0\td\0")],
            Err(VcsError::Failed(r#""d" is recorded with mode 100644 and cannot be recorded as NestedRepository"#.into())),
        ),
        (vec![ok(b""), prefix.clone(), listing.clone(), refused], failure),
        (vec![ok(b""), prefix, listing, ok(b"")], Ok(())),
    ] {
        let count = replies.len();
        let mut script = vec![GitScripted::LockPaths(Ok(vec!["index.lock".into()]))];
        for (i, reply) in replies.into_iter().enumerate() {
            if i == 0 || i == 3 {
                script.push(GitScripted::LocksLeft(vec![]));
            }
            script.push(GitScripted::Reply(Ok(reply)));
        }
        let run = ScriptedGitRun::new(script);
        assert_eq!(git_track_paths_with_kinds(&run, policy, dir, &paths), expected);
        let asked = run.asked();
        let mut calls = asked.iter();
        let Some(GitAsked::LockPaths(lock)) = calls.next() else { panic!("{asked:?}") };
        assert_eq!(lock.dir, dir);
        assert_eq!(lock.policy, policy);
        assert!(lock.index && lock.refs.is_empty() && !lock.shallow && !lock.config && !lock.config_worktree);
        assert!(lock.control.is_none());
        type Request = (&'static [&'static str], GitLimit, Option<&'static [u8]>);
        let requests: [Request; 4] = [
            (&["-c", "core.autocrlf=false", "--literal-pathspecs", "add", "-f", "--pathspec-from-file=-",
                "--pathspec-file-nul"], GitLimit::Unlimited, Some(b"[a]\0b*\0c\0d")),
            (&["-c", "diff.autoRefreshIndex=false", "rev-parse", "--show-prefix"], GitLimit::Bounded, None),
            (&["-c", "diff.autoRefreshIndex=false", "ls-files", "-s", "-z"], GitLimit::Unlimited, None),
            (&["update-index", "-z", "--index-info"], GitLimit::Unlimited,
                Some(b"100644 A\tsub/[a]\x00100755 B\tsub/b*\x00120000 C\tsub/c\x00160000 D\tsub/d\0")),
        ];
        for (args, limit, stdin) in requests.into_iter().take(count) {
            if stdin.is_some() {
                let Some(GitAsked::LocksLeftAfter(locks)) = calls.next() else { panic!("{asked:?}") };
                assert_eq!(locks, &[Path::new("index.lock")]);
            }
            let Some(GitAsked::Reply(req)) = calls.next() else { panic!("{asked:?}") };
            assert_eq!(req.cwd, dir);
            assert_eq!(req.policy, policy);
            assert_eq!(req.args, args);
            assert_eq!(req.limit, limit);
            assert_eq!(req.stdin.as_deref(), stdin);
            assert!(req.control.is_none());
            assert_eq!(req.env, [
                ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
                ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
                ("GIT_ADVICE".into(), Some("0".into())),
            ]);
        }
        assert!(calls.next().is_none());
    }
}
