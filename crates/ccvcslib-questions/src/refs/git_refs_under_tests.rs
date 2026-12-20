// codechi:test zut
use super::git_refs_under;
use ccvcslib_data::{GitEnvPolicy::Hook, RefValue, Revision, VcsError};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn refs_under_requests_and_answers() {
    let dir = Path::new("repo");
    let idle = ScriptedGitRun::new(vec![]);
    for prefix in ["main", "heads/", "-refs/", "--count=1", "HEAD"] {
        assert_eq!(git_refs_under(&idle, Hook, dir, prefix), Err(VcsError::Failed("not a full ref name".into())));
        assert!(idle.asked().is_empty());
    }
    let lines = b"abcd refs/heads/main\nef01 refs/tags/v1\n";
    let branch = RefValue { name: "refs/heads/main".into(), id: Revision("abcd".into()) };
    let tag = RefValue { name: "refs/tags/v1".into(), id: Revision("ef01".into()) };
    for (prefix, reply, expected) in [
        ("", GitReply::Ok(lines.to_vec()), Ok(vec![branch.clone(), tag])),
        ("refs/heads/m", GitReply::Ok(lines.to_vec()), Ok(vec![branch])),
        ("refs/none", GitReply::Ok(lines.to_vec()), Ok(vec![])),
        ("", GitReply::Unavailable, Err(VcsError::Unavailable)),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(reply))]);
        assert_eq!(git_refs_under(&run, Hook, dir, prefix), expected);
        let asked = run.asked();
        let [GitAsked::Reply(req)] = asked.as_slice() else { panic!("{asked:?}") };
        assert_eq!(req.args, ["-c", "diff.autoRefreshIndex=false", "for-each-ref", "--format=%(objectname) %(refname)"]);
        assert_eq!(req.cwd, dir);
        assert_eq!(req.policy, Hook);
        assert_eq!(req.limit, GitLimit::Unlimited);
        assert_eq!(req.stdin, None);
        assert_eq!(req.env, [
            ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
            ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
            ("GIT_ADVICE".into(), Some("0".into())),
            ("GIT_NO_LAZY_FETCH".into(), Some("1".into())),
        ]);
    }
}
