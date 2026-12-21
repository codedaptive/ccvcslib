// codechi:test zut
use crate::git_commit_details;
use ccvcslib_data::{GitEnvPolicy::Lifecycle, Revision, VcsError};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

pub(super) fn check_commit_reads(asked: &[GitAsked], id: &str) {
    let GitAsked::Reply(batch) = &asked[0] else { panic!() };
    assert_eq!(batch.args, ["-c", "diff.autoRefreshIndex=false", "cat-file", "--batch"]);
    assert_eq!(batch.stdin, Some(format!("{id}\n").into_bytes()));
    for request in asked {
        let (GitAsked::Reply(req) | GitAsked::Output(req)) = request else { panic!() };
        assert_eq!(req.cwd, Path::new("repo"));
        assert_eq!(req.policy, Lifecycle);
        assert_eq!(req.limit, GitLimit::Bounded);
        assert_eq!(req.env, [
            ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())), ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
            ("GIT_ADVICE".into(), Some("0".into())), ("GIT_NO_LAZY_FETCH".into(), Some("1".into())),
        ]);
    }
}

#[test]
fn git_commit_details_requests_and_answers() {
    let ask = |run: &ScriptedGitRun, id: &str| git_commit_details(run, Lifecycle, Path::new("repo"), &Revision(id.into()));
    for id in ["abcd", &"a".repeat(39), &"a".repeat(41), &"a".repeat(65), "--all", "HEAD", &format!("{}^", "a".repeat(39)), ""] {
        let run = ScriptedGitRun::new(vec![]);
        assert_eq!(ask(&run, id), Err(VcsError::Failed("not a revision id".into())));
        assert!(run.asked().is_empty());
    }
    let id = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let tree = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    let object = format!("tree {tree}\nauthor A\ncommitter B\n\nstored\n");
    let commit = GitReply::Ok(format!("{id} commit {}\n{object}\n", object.len()).into_bytes());
    let exit = GitReply::Exit { status: Some(128), args: vec![], signal: None, stderr: "bad".into() };
    for (replies, expected) in [
        (vec![exit.clone()], Err(Some(128))),
        (vec![GitReply::Ok(format!("{id} tag 0\n\n").into_bytes())], Err(None)),
        (vec![commit.clone(), exit], Err(Some(128))),
        (vec![commit, GitReply::Ok(b"Amy\na@x\n1 +0000\nBen\nb@x\n2 +0000\n\nlog".to_vec())], Ok(())),
    ] {
        let count = replies.len();
        let run = ScriptedGitRun::new(replies.into_iter().map(|r| GitScripted::Reply(Ok(r))).collect());
        let result = ask(&run, id).map(|details| {
            assert_eq!(details.tree, Revision(tree.into()));
            assert_eq!(details.author.name, "Amy");
            assert_eq!(details.committer.email, "b@x");
            assert_eq!(details.message, "stored\n");
        });
        assert_eq!(result.map_err(|e| match e { VcsError::Failed(f) => f.exit_status, _ => panic!() }), expected);
        let asked = run.asked();
        assert_eq!(asked.len(), count);
        check_commit_reads(&asked, id);
        if count == 2 {
            let GitAsked::Reply(log) = &asked[1] else { panic!() };
            assert_eq!(log.args, ["-c", "diff.autoRefreshIndex=false", "log", "-1", "--no-walk", "--encoding=UTF-8",
                "--no-use-mailmap", "--no-show-signature", "--no-color", "--date=raw",
                "--format=format:%an%n%ae%n%ad%n%cn%n%ce%n%cd%n%n%B", id, "--"]);
            assert_eq!(log.stdin, None);
        }
    }
}
