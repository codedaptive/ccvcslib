// codechi:test zut
use super::git_ref_value;
use ccvcslib_data::{GitEnvPolicy::Hook, Revision, VcsError};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn ref_value_requests_and_answers() {
    let dir = Path::new("repo");
    let read = &[("GIT_NO_LAZY_FETCH", Some("1"))][..];
    let idle = ScriptedGitRun::new(vec![]);
    for name in ["main", "heads/main", "-refs/heads/main", "--all", "", "HEAD"] {
        assert_eq!(git_ref_value(&idle, Hook, dir, name, read), Err(VcsError::Failed("not a full ref name".into())));
        assert!(idle.asked().is_empty());
    }
    for (own, reply, expected) in [
        (read, GitReply::Ok(b"abcd refs/heads/a\n".to_vec()), Ok(Some(Revision("abcd".into())))),
        (&[], GitReply::Exit { status: Some(128), stderr: "fatal: \'refs/heads/a\' - not a valid ref\n".into(),
            args: vec![], signal: None }, Ok(None)),
        (read, GitReply::Exit { status: Some(128), stderr: "not a git repository".into(), args: vec![], signal: None },
            Err(VcsError::NotAWorkingCopy)),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(reply))]);
        assert_eq!(git_ref_value(&run, Hook, dir, "refs/heads/a", own), expected);
        let asked = run.asked();
        let [GitAsked::Reply(req)] = asked.as_slice() else { panic!("{asked:?}") };
        assert_eq!(req.args, ["-c", "diff.autoRefreshIndex=false", "show-ref", "--verify", "--end-of-options", "refs/heads/a"]);
        assert_eq!(req.cwd, dir);
        assert_eq!(req.policy, Hook);
        assert_eq!(req.limit, GitLimit::Bounded);
        assert_eq!(req.stdin, None);
        let mut env = vec![
            ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
            ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
            ("GIT_ADVICE".into(), Some("0".into())),
        ];
        if !own.is_empty() {
            env.push(("GIT_NO_LAZY_FETCH".into(), Some("1".into())));
        }
        assert_eq!(req.env, env);
    }
}
