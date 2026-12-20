// codechi:test zut
use super::git_revision;
use ccvcslib_data::{GitEnvPolicy::Hook, Revision, VcsError};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn revision_requests_and_answers() {
    let dir = Path::new("repo");
    let read = &[("GIT_NO_LAZY_FETCH", Some("1"))][..];
    for (own, reply, expected) in [
        (read, GitReply::Ok(b"  abcd\n".to_vec()), Ok(Revision("abcd".into()))),
        (&[], GitReply::Ok(b"ef01\n".to_vec()), Ok(Revision("ef01".into()))),
        (read, GitReply::Ok(b" \n".to_vec()), Err(VcsError::Failed("empty answer".into()))),
        (read, GitReply::NotAWorkingCopy, Err(VcsError::NotAWorkingCopy)),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(reply))]);
        assert_eq!(git_revision(&run, Hook, dir, own), expected);
        let asked = run.asked();
        let [GitAsked::Reply(req)] = asked.as_slice() else { panic!("{asked:?}") };
        assert_eq!(req.args, ["-c", "diff.autoRefreshIndex=false", "rev-parse", "HEAD"]);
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
