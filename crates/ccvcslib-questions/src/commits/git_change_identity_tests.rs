// codechi:test zut
use crate::git_change_identity;
use ccvcslib_data::{GitEnvPolicy::Lifecycle, Revision, VcsError};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn git_change_identity_requests_and_answers() {
    let ask = |run: &ScriptedGitRun, id: &str| git_change_identity(run, Lifecycle, Path::new("repo"), &Revision(id.into()));
    for id in ["abcd", "HEAD", "--output=x", &"a".repeat(41), &"a".repeat(39), &"g".repeat(40), ""] {
        let run = ScriptedGitRun::new(vec![]);
        assert_eq!(ask(&run, id), Err(VcsError::Failed("not a revision id".into())));
        assert!(run.asked().is_empty());
    }
    let id = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let exit = GitReply::Exit { status: Some(128), stderr: "unknown".into(), args: vec![], signal: None };
    let patch = GitReply::Ok(b"patch\xff\n".to_vec());
    let hash = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    for (replies, expected) in [
        (vec![exit.clone()], Err(Some(128))),
        (vec![GitReply::Ok(vec![])], Ok(None)),
        (vec![patch.clone(), exit], Err(Some(128))),
        (vec![patch, GitReply::Ok(format!("{hash} {id}\n").into_bytes())], Ok(Some(hash.into()))),
    ] {
        let count = replies.len();
        let run = ScriptedGitRun::new(replies.into_iter().map(|r| GitScripted::Reply(Ok(r))).collect());
        assert_eq!(ask(&run, id).map_err(|e| match e { VcsError::Failed(f) => f.exit_status, _ => panic!() }), expected);
        let asked = run.asked();
        assert_eq!(asked.len(), count);
        let GitAsked::Reply(diff) = &asked[0] else { panic!() };
        assert_eq!(diff.args[12..], ["diff-tree", "-p", "--root", "--diff-merges=first-parent", "--no-color",
            "--no-ext-diff", "--no-textconv", "--no-renames", "--no-relative", "--src-prefix=a/", "--dst-prefix=b/",
            "--diff-algorithm=myers", "--indent-heuristic", "--unified=3", "--ignore-submodules=none",
            "--submodule=short", "--full-index", "--end-of-options", id]);
        assert_eq!(diff.env[7..], [("GIT_ATTR_SOURCE".into(), Some(id.into()))]);
        assert_eq!(diff.stdin, None);
        assert_eq!(diff.limit, GitLimit::Bounded);
        if count == 2 {
            let GitAsked::Reply(stable) = &asked[1] else { panic!() };
            assert_eq!(stable.args, ["-c", "diff.autoRefreshIndex=false", "patch-id", "--stable"]);
            assert_eq!(stable.stdin, Some(b"patch\xff\n".to_vec()));
            assert_eq!(stable.limit, GitLimit::Bounded);
            assert_eq!(stable.env, [
                ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())), ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
                ("GIT_ADVICE".into(), Some("0".into())), ("GIT_NO_LAZY_FETCH".into(), Some("1".into())),
            ]);
        }
    }
}
