// codechi:test zut
use super::git_working_copy_root;
use ccvcslib_data::{GitEnvPolicy::Hook, VcsError};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn working_copy_root_requests_and_answers() {
    let dir = Path::new("repo");
    for (reply, expected) in [
        (GitReply::Ok(b"/repo \n\n".to_vec()), Ok("/repo \n".into())),
        (GitReply::Ok(vec![255]), Err(VcsError::Failed("answer is not UTF-8".into()))),
        (GitReply::Ok(vec![10]), Err(VcsError::Failed("empty answer".into()))),
        (GitReply::Exit { status: Some(128), stderr: "not a git repository".into(), args: vec![], signal: None },
            Err(VcsError::NotAWorkingCopy)),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(reply))]);
        assert_eq!(git_working_copy_root(&run, Hook, dir), expected);
        let asked = run.asked();
        let [GitAsked::Reply(req)] = asked.as_slice() else { panic!("{asked:?}") };
        assert_eq!(req.args, ["-c", "diff.autoRefreshIndex=false", "rev-parse", "--show-toplevel"]);
        assert_eq!(req.cwd, dir);
        assert_eq!(req.policy, Hook);
        assert_eq!(req.limit, GitLimit::Bounded);
        assert_eq!(req.stdin, None);
    }
}
