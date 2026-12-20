// codechi:test zut
use crate::git_pack_store;
use ccvcslib_data::{GitEnvPolicy, VcsError, VcsFailure};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::path::{Path, PathBuf};

#[test]
fn pack_store_requests_and_answers() {
    let dir = Path::new("repo");
    let lock = PathBuf::from("common/packed-refs.lock");
    let exit = GitReply::Exit { status: Some(3), stderr: "denied\n".into(), signal: None, args: vec![] };
    for (reply, expected) in [
        (GitReply::Ok(vec![]), Ok(())),
        (GitReply::Ok(b"packed".to_vec()), Ok(())),
        (exit, Err(VcsError::Failed(VcsFailure::new("denied", Some(3))))),
        (GitReply::Unavailable, Err(VcsError::Unavailable)),
        (GitReply::Failed("start".into()), Err(VcsError::Failed("start".into()))),
    ] {
        let run = ScriptedGitRun::new(vec![
            GitScripted::LockPaths(Ok(vec![lock.clone()])),
            GitScripted::LocksLeft(vec![]),
            GitScripted::Reply(Ok(reply)),
        ]);
        assert_eq!(git_pack_store(&run, GitEnvPolicy::Hook, dir), expected);
        let [GitAsked::LockPaths(paths), GitAsked::LocksLeftAfter(locks), GitAsked::Reply(req)] = &run.asked()[..]
            else { panic!("expected lock lookup and monitored gc") };
        assert_eq!(paths.policy, GitEnvPolicy::Hook);
        assert_eq!(paths.dir, dir);
        assert_eq!(paths.refs, ["packed-refs"]);
        assert!(!paths.index && !paths.shallow && !paths.config && !paths.config_worktree && paths.control.is_none());
        assert_eq!(locks.as_slice(), std::slice::from_ref(&lock));
        assert_eq!(req.cwd, dir);
        assert_eq!(req.policy, GitEnvPolicy::Hook);
        assert_eq!(req.args, ["maintenance", "run", "--task=gc"]);
        assert_eq!(req.stdin, None);
        assert_eq!(req.limit, GitLimit::Unlimited);
        assert!(req.control.is_none());
        assert_eq!(req.env, [
            ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
            ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
            ("GIT_ADVICE".into(), Some("0".into())),
        ]);
    }
    let run = ScriptedGitRun::new(vec![GitScripted::LockPaths(Err(VcsError::Unavailable))]);
    assert_eq!(git_pack_store(&run, GitEnvPolicy::Hook, dir), Err(VcsError::Unavailable));
    assert!(matches!(&run.asked()[..], [GitAsked::LockPaths(_)]));
}
