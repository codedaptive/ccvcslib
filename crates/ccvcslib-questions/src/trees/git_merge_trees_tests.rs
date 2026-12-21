// codechi:test zut
use crate::git_merge_trees;
use ccvcslib_data::{GitEnvPolicy, MergeOutcome, Revision, VcsError, VcsFailure};
use ccvcslib_run_api::{GitAsked, GitLimit, GitScripted, ScriptedGitRun, scripted_output};
use std::path::Path;

#[test]
fn git_merge_trees_requests_and_answers() {
    let dir = Path::new("repo");
    let run = ScriptedGitRun::new(vec![]);
    let (id, short) = (Revision("1".repeat(40)), Revision("abc".into()));
    for (ours, theirs, base, attributes_from) in [
        (&short, &id, None, &id),
        (&id, &short, None, &id),
        (&id, &id, Some(&short), &id),
        (&id, &id, None, &short),
    ] {
        assert_eq!(
            git_merge_trees(&run, GitEnvPolicy::Lifecycle, dir, ours, theirs, base, attributes_from),
            Err(VcsError::Failed(VcsFailure::new("not a revision id", None))),
            "{ours:?} {theirs:?} {base:?} {attributes_from:?}"
        );
    }
    assert!(run.asked().is_empty());
    let theirs = Revision("2".repeat(40));
    let base = Revision("3".repeat(40));
    let attr = Revision("4".repeat(40));
    let tree = Revision("5".repeat(40));
    let clean = format!("{}\0", tree.0);
    let explicit = [format!("--attr-source={}", "4".repeat(40)), "merge-tree".into(), "--write-tree".into(),
        "-z".into(), "--name-only".into(), format!("--merge-base={}", "3".repeat(40)), "--end-of-options".into(),
        "1".repeat(40), "2".repeat(40)];
    let implicit = [&explicit[..5], &explicit[6..]].concat();
    let fail = |message, code| {
        let mut failure = VcsFailure::new(message, code);
        failure.args = implicit.clone();
        Err(VcsError::Failed(failure))
    };
    let conflict = |rest: &[u8]| Ok(scripted_output(1, &[clean.as_bytes(), rest].concat(), b""));
    for (given, output, expected) in [
        (Some(&base), Ok(scripted_output(0, clean.as_bytes(), b"")), Ok(MergeOutcome::Clean { tree: tree.clone() })),
        (None, conflict(b"a\0b\0\0info"), Ok(MergeOutcome::Conflicted { tree, paths: vec!["a".into(), "b".into()] })),
        (None, Ok(scripted_output(0, b"bad", b"")), fail("merge-tree answered no tree id: \"bad\"", None)),
        (None, conflict(b""), fail("merge-tree answered a conflict naming no path", None)),
        (None, conflict(b"path"), fail("merge-tree answer ends in a path with no NUL: \"path\"", None)),
        (None, conflict(b"\xff\0"), fail("merge-tree named a path that is not UTF-8: \"�\"", None)),
        (None, Ok(scripted_output(1, b"", b"failed")), fail("failed", Some(1))),
        (None, Ok(scripted_output(7, b"", b"denied\n")), fail("denied", Some(7))),
        (None, Err(VcsError::Unavailable), Err(VcsError::Unavailable)),
        (None, Err(VcsError::Failed("start".into())), Err(VcsError::Failed("start".into()))),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Output(output)]);
        assert_eq!(git_merge_trees(&run, GitEnvPolicy::Hook, dir, &id, &theirs, given, &attr), expected);
        let [GitAsked::Output(req)] = &run.asked()[..] else { panic!("expected one merge") };
        let args = if given.is_some() { &explicit[..] } else { &implicit[..] };
        assert_eq!(req.limit, GitLimit::Bounded);
        assert_eq!(req.args, args.iter().map(String::as_str).collect::<Vec<_>>());
        assert_eq!(req.cwd, dir);
        assert_eq!(req.policy, GitEnvPolicy::Hook);
        assert_eq!(req.stdin, None);
        assert!(req.control.is_none());
        assert_eq!(req.env, [
            ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
            ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
            ("GIT_ADVICE".into(), Some("0".into())),
        ]);
    }
}
