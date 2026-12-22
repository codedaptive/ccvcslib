// codechi:test zut
use super::git_checked_out;
use ccvcslib_data::{GitEnvPolicy::Hook, CheckedOut, Revision, VcsError};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn checked_out_requests_and_answers() {
    let dir = Path::new("repo");
    for (reply, expected) in [
        (GitReply::Ok(b"# branch.oid abcd\0# branch.head main\0".to_vec()),
            Ok(CheckedOut { branch: Some("refs/heads/main".into()), revision: Some(Revision("abcd".into())) })),
        (GitReply::Ok(b"# branch.oid (initial)\0# branch.head new\0".to_vec()),
            Ok(CheckedOut { branch: Some("refs/heads/new".into()), revision: None })),
        (GitReply::Ok(b"# branch.oid abcd\0# branch.head (detached)\0".to_vec()),
            Ok(CheckedOut { branch: None, revision: Some(Revision("abcd".into())) })),
        (GitReply::Ok(b"# branch.oid abcd\0# branch.head (null)\0".to_vec()),
            Err(VcsError::Failed("HEAD names no branch git status can show".into()))),
        (GitReply::Exit { status: Some(2), stderr: "bad".into(), args: vec![], signal: None },
            Err(VcsError::Failed(ccvcslib_data::VcsFailure::new("bad", Some(2))))),
        (GitReply::Exit { status: Some(128), stderr: "not a git repository".into(), args: vec![], signal: None },
            Err(VcsError::NotAWorkingCopy)),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(reply))]);
        assert_eq!(git_checked_out(&run, Hook, dir), expected);
        let asked = run.asked();
        let [GitAsked::Reply(req)] = asked.as_slice() else { panic!("{asked:?}") };
        assert_eq!(req.args, ["-c", "diff.autoRefreshIndex=false", "status", "--porcelain=v2", "--branch", "-z",
            "--untracked-files=no", "--no-renames", "--ignore-submodules=all"]);
        assert_eq!(req.cwd, dir);
        assert_eq!(req.policy, Hook);
        assert_eq!(req.limit, GitLimit::Bounded);
        assert_eq!(req.stdin, None);
    }
}
