// codechi:test zut
use super::git_stored_contents_up_to;
use ccvcslib_data::{GitEnvPolicy::Hook, VcsError};
use ccvcslib_run_api::{GitAsked, GitLimit, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn stored_contents_up_to_requests_and_answers() {
    let dir = Path::new("repo");
    let idle = ScriptedGitRun::new(vec![]);
    assert_eq!(git_stored_contents_up_to(&idle, Hook, dir, &[], 2), Ok(vec![]));
    assert_eq!(git_stored_contents_up_to(&idle, Hook, dir, &["abcd".into(), "HEAD".into()], 2),
        Err(VcsError::Failed("not a revision id".into())));
    assert!(idle.asked().is_empty());

    let batch = b"abcd blob 4\na\0bc\nface blob 1\nd\n".as_slice();
    for (max_bytes, stdout, expected) in [
        (2, batch, Ok(vec![b"a\0".to_vec(), b"d".to_vec()])),
        (0, batch, Ok(vec![vec![], vec![]])),
        (0, b"abcd blob 1\na\nface missing\n", Err(VcsError::Failed("cat-file: missing object".into()))),
        (2, b"abcd blob 1\na\n", Err(VcsError::Failed("cat-file: expected 2 objects, got 1".into()))),
        (2, b"abcd blob 0\n\nface blob 0\n\nfeed blob 0\n\n", Err(VcsError::Failed("cat-file: expected 2 objects, got 3".into()))),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Batch(Ok(stdout.to_vec()))]);
        let result = git_stored_contents_up_to(&run, Hook, dir, &["abcd".into(), "face".into()], max_bytes);
        assert_eq!(result, expected, "{max_bytes}: {stdout:?}");
        let asked = run.asked();
        let [GitAsked::ObjectHeads(req, limit)] = asked.as_slice() else { panic!("{asked:?}") };
        assert_eq!(*limit, max_bytes);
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
