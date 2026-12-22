// codechi:test zut
use crate::git_commit_tree;
use ccvcslib_data::{GitEnvPolicy, Person, Revision, VcsError, VcsFailure};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitRequest, GitScripted, ScriptedGitRun};
use std::path::Path;

pub(super) fn check_refusals<T: std::fmt::Debug>(
    commit: impl Fn(&ScriptedGitRun, &Revision, &[Revision], &str, Option<&Person>, Option<&Person>) -> Result<T, VcsError>,
) {
    let tree = Revision("a".repeat(40));
    let bad = Revision("abc".into());
    let person = Person { name: "a<b".into(), email: "x".into(), date: "1 +0000".into() };
    let email = Person { name: "a".into(), email: "b>".into(), ..person.clone() };
    let nul = Person { name: "a\0".into(), ..person.clone() };
    let line = Person { name: "a".into(), email: "x\n".into(), ..person.clone() };
    let date = Person { name: "a".into(), date: "\r".into(), ..person.clone() };
    for (id, parents, message, author, committer, reason) in [
        (&bad, &[][..], "m", None, None, "not a revision id"),
        (&tree, std::slice::from_ref(&bad), "m", None, None, "not a revision id"),
        (&tree, &[], "m\0", None, None, "message contains NUL"),
        (&tree, &[], "m", Some(&person), None, "GIT_AUTHOR_NAME holds a character git cannot record: \"a<b\""),
        (&tree, &[], "m", None, Some(&email), "GIT_COMMITTER_EMAIL holds a character git cannot record: \"b>\""),
        (&tree, &[], "m", Some(&date), None, "GIT_AUTHOR_DATE holds a character git cannot record: \"\\r\""),
        (&tree, &[], "m", None, Some(&nul), "GIT_COMMITTER_NAME holds a character git cannot record: \"a\\0\""),
        (&tree, &[], "m", Some(&line), None, "GIT_AUTHOR_EMAIL holds a character git cannot record: \"x\\n\""),
    ] {
        let run = ScriptedGitRun::new(vec![]);
        assert_eq!(commit(&run, id, parents, message, author, committer).unwrap_err(), VcsError::Failed(reason.into()));
        assert!(run.asked().is_empty(), "{reason}");
    }
}

pub(super) fn check_commit(req: &GitRequest, flag: &str, limit: GitLimit) {
    assert_eq!(req.cwd, Path::new("repo"));
    assert_eq!(req.policy, GitEnvPolicy::Hook);
    assert_eq!(req.args, ["commit-tree", flag, "-p", &"b".repeat(40), "-p", &"c".repeat(40), "-F", "-",
        "--end-of-options", &"a".repeat(40)]);
    assert_eq!(req.stdin.as_deref(), Some(b" m\nnext".as_slice()));
    assert_eq!(req.limit, limit);
    assert!(req.control.is_none());
    assert_eq!(req.env, [
        ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
        ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
        ("GIT_ADVICE".into(), Some("0".into())),
        ("GIT_AUTHOR_NAME".into(), Some("Alice".into())),
        ("GIT_AUTHOR_EMAIL".into(), Some("a@example.org".into())),
        ("GIT_AUTHOR_DATE".into(), Some("1234567890 +0100".into())),
        ("GIT_COMMITTER_NAME".into(), None),
        ("GIT_COMMITTER_EMAIL".into(), None),
        ("GIT_COMMITTER_DATE".into(), None),
    ]);
}

#[test]
fn commit_tree_requests_and_answers() {
    let dir = Path::new("repo");
    check_refusals(|run, tree, parents, msg, a, c| git_commit_tree(run, GitEnvPolicy::Hook, dir, tree, parents, msg, a, c));
    let author = Person { name: "Alice".into(), email: "a@example.org".into(), date: "1234567890 +0100".into() };
    let parents = [Revision("b".repeat(40)), Revision("c".repeat(40))];
    let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(GitReply::Ok(vec![b'f'; 40])))]);
    let root = git_commit_tree(&run, GitEnvPolicy::Lifecycle, dir, &Revision("a".repeat(40)), &[], "", None, Some(&author));
    assert_eq!(root, Ok(Revision("f".repeat(40))));
    let [GitAsked::Reply(root)] = &run.asked()[..] else { panic!("expected one root commit") };
    assert_eq!(root.args, ["commit-tree", "--no-gpg-sign", "-F", "-", "--end-of-options", &"a".repeat(40)]);
    assert_eq!(root.stdin, Some(vec![]));
    assert_eq!(root.env[3..], [
        ("GIT_AUTHOR_NAME".into(), None),
        ("GIT_AUTHOR_EMAIL".into(), None),
        ("GIT_AUTHOR_DATE".into(), None),
        ("GIT_COMMITTER_NAME".into(), Some("Alice".into())),
        ("GIT_COMMITTER_EMAIL".into(), Some("a@example.org".into())),
        ("GIT_COMMITTER_DATE".into(), Some("1234567890 +0100".into())),
    ]);
    let exit = GitReply::Exit { status: Some(128), stderr: "bad tree\n".into(), signal: None, args: vec![] };
    for (reply, expected) in [
        (GitReply::Ok(vec![b'd'; 40]), Ok(Revision("d".repeat(40)))),
        (GitReply::Ok(vec![]), Err(VcsError::Failed("empty answer".into()))),
        (GitReply::Ok(b"x\n".to_vec()), Err(VcsError::Failed("commit-tree answered no commit id: \"x\"".into()))),
        (exit, Err(VcsError::Failed(VcsFailure::new("bad tree", Some(128))))),
        (GitReply::Failed("start".into()), Err(VcsError::Failed("start".into()))),
        (GitReply::Unavailable, Err(VcsError::Unavailable)),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(reply))]);
        let result = git_commit_tree(&run, GitEnvPolicy::Hook, dir, &Revision("a".repeat(40)), &parents,
            " m\nnext", Some(&author), None);
        assert_eq!(result, expected);
        let [GitAsked::Reply(req)] = &run.asked()[..] else { panic!("expected one unsigned commit") };
        check_commit(req, "--no-gpg-sign", GitLimit::Bounded);
    }
}
