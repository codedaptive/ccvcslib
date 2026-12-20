// codechi:test zut
use super::git_stored_contents;
use ccvcslib_data::{GitEnvPolicy::Hook, VcsError};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn stored_contents_requests_and_answers() {
    let dir = Path::new("repo");
    let idle = ScriptedGitRun::new(vec![]);
    assert_eq!(git_stored_contents(&idle, Hook, dir, &[]), Ok(vec![]));
    let id = "8baef1b4abc478178b004d62031cf7fe6db6f903";
    for ids in [
        vec!["abcd", "HEAD"], vec!["not-hex"], vec!["HEAD"], vec!["--batch-all-objects"],
        vec![""], vec![id, "HEAD:README.md"], vec![id, "abc"],
    ] {
        let ids: Vec<String> = ids.into_iter().map(String::from).collect();
        assert_eq!(git_stored_contents(&idle, Hook, dir, &ids), Err(VcsError::Failed("not a revision id".into())), "{ids:?}");
        assert!(idle.asked().is_empty());
    }
    for (reply, expected) in [
        (GitReply::Ok(b"abcd blob 2\na\0\nface blob 1\nb\n".to_vec()), Ok(vec![vec![97, 0], vec![98]])),
        (GitReply::Ok(b"abcd missing\n".to_vec()), Err(VcsError::Failed("cat-file: header \"abcd missing\"".into()))),
        (GitReply::Exit { status: Some(128), stderr: "not a git repository".into(), args: vec![], signal: None },
            Err(VcsError::NotAWorkingCopy)),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(reply))]);
        assert_eq!(git_stored_contents(&run, Hook, dir, &["abcd".into(), "face".into()]), expected);
        let asked = run.asked();
        let [GitAsked::Reply(req)] = asked.as_slice() else { panic!("{asked:?}") };
        assert_eq!(req.args, ["-c", "diff.autoRefreshIndex=false", "cat-file", "--batch"]);
        assert_eq!(req.cwd, dir);
        assert_eq!(req.policy, Hook);
        assert_eq!(req.limit, GitLimit::Unlimited);
        assert_eq!(req.stdin, Some(b"abcd\nface\n".to_vec()));
        assert_eq!(req.env, [
            ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
            ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
            ("GIT_ADVICE".into(), Some("0".into())),
            ("GIT_NO_LAZY_FETCH".into(), Some("1".into())),
        ]);
    }
}
