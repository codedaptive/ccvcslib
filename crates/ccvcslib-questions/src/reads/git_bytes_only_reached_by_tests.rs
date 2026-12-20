// codechi:test zut
use super::git_bytes_only_reached_by;
use ccvcslib_data::{GitEnvPolicy::Hook, VcsFailure, VcsError};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn bytes_only_reached_by_requests_and_answers() {
    let dir = Path::new("repo");
    let idle = ScriptedGitRun::new(vec![]);
    assert_eq!(git_bytes_only_reached_by(&idle, Hook, dir, &[]), Ok(0));
    assert_eq!(git_bytes_only_reached_by(&idle, Hook, dir, &["main".into()]),
        Err(VcsError::Failed("not a full ref name".into())));
    for bad in ["..", "@{", "^", "~", ":", "?", "*", "[", "\\", "\0", " ", "\t"] {
        let name = format!("refs/a{bad}b");
        assert_eq!(git_bytes_only_reached_by(&idle, Hook, dir, &["refs/good".into(), name.clone()]),
            Err(VcsError::Failed(format!("not a plain ref name: '{name}'").into())));
    }
    assert!(idle.asked().is_empty());
    for (reply, expected) in [
        (GitReply::Ok(b"123\n".to_vec()), Ok(123)),
        (GitReply::Ok(b"+3".to_vec()), Err(VcsError::Failed("not a byte count: \"+3\"".into()))),
        (GitReply::Ok(b"18446744073709551616".to_vec()),
            Err(VcsError::Failed("byte count out of range: 18446744073709551616".into()))),
        (GitReply::Exit { status: Some(128), stderr: "bad revision 'refs/b'".into(), args: vec![], signal: None },
            Err(VcsError::Failed(VcsFailure::new("bad revision 'refs/b'", Some(128))))),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(reply))]);
        assert_eq!(git_bytes_only_reached_by(&run, Hook, dir, &["refs/a".into(), "refs/b".into()]), expected);
        let asked = run.asked();
        let [GitAsked::Reply(req)] = asked.as_slice() else { panic!("{asked:?}") };
        assert_eq!(req.args, ["-c", "diff.autoRefreshIndex=false", "rev-list", "--objects", "--disk-usage", "--not",
            "--exclude=refs/a", "--exclude=refs/b", "--all", "--not", "--end-of-options", "refs/a", "refs/b", "--"]);
        assert_eq!(req.cwd, dir);
        assert_eq!(req.policy, Hook);
        assert_eq!(req.limit, GitLimit::Bounded);
        assert_eq!(req.stdin, None);
    }
}
