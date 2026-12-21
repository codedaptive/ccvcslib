// codechi:test zut
use super::git_system_version;
use ccvcslib_data::{GitEnvPolicy::Hook, SystemVersion, VcsError};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn system_version_requests_and_answers() {
    let dir = Path::new("repo");
    for (reply, expected) in [
        (GitReply::Ok(b"git version 2.46.0.windows.1\n".to_vec()),
            Ok(SystemVersion { found: "2.46.0.windows.1".into(), meets_write_floor: true })),
        (GitReply::Ok(b"git version 2.45.9\n".to_vec()),
            Ok(SystemVersion { found: "2.45.9".into(), meets_write_floor: false })),
        (GitReply::Ok(b"bad\n".to_vec()), Err(VcsError::Failed("git version not readable: \"bad\"".into()))),
        (GitReply::Ok(vec![]), Err(VcsError::Failed("empty answer".into()))),
        (GitReply::Ok(vec![255]), Err(VcsError::Failed("answer is not UTF-8".into()))),
        (GitReply::Unavailable, Err(VcsError::Unavailable)),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(reply))]);
        assert_eq!(git_system_version(&run, Hook, dir), expected);
        let asked = run.asked();
        let [GitAsked::Reply(req)] = asked.as_slice() else { panic!("{asked:?}") };
        assert_eq!(req.args, ["-c", "diff.autoRefreshIndex=false", "version"]);
        assert_eq!(req.cwd, dir);
        assert_eq!(req.policy, Hook);
        assert_eq!(req.limit, GitLimit::Bounded);
        assert_eq!(req.stdin, None);
    }
}
