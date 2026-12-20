// codechi:test zut
use super::git_top_level;
use ccvcslib_data::{GitEnvPolicy, VcsError, VcsFailure};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitRequest, GitScripted, ScriptedGitRun};
use std::ffi::OsString;
use std::path::Path;

pub(super) fn refusal() -> GitReply {
    GitReply::Exit { status: Some(128), stderr: "denied\n".into(), args: vec![], signal: None }
}

pub(super) fn denied() -> VcsError {
    VcsError::Failed(VcsFailure::new("denied", Some(128)))
}

pub(super) fn check(row: &str, req: &GitRequest, cwd: &str, args: &[&str], limit: GitLimit, read: bool) {
    assert_eq!(req.cwd, Path::new(cwd), "{row}");
    assert_eq!(req.args, args.iter().map(OsString::from).collect::<Vec<_>>(), "{row}");
    assert_eq!(req.policy, GitEnvPolicy::Lifecycle, "{row}");
    assert_eq!(req.limit, limit, "{row}");
    assert!(req.stdin.is_none() && req.control.is_none(), "{row}");
    let mut env = vec![
        ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
        ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
        ("GIT_ADVICE".into(), Some("0".into())),
    ];
    if read {
        env.push(("GIT_OPTIONAL_LOCKS".into(), Some("0".into())));
    }
    assert_eq!(req.env, env, "{row}");
}

pub(super) const TOP: &[&str] = &["-c", "diff.autoRefreshIndex=false", "rev-parse", "--show-toplevel"];

#[test]
fn top_level() {
    for (row, reply, expected) in [
        ("space", GitReply::Ok(b"/repo \n".to_vec()), Ok("/repo ".into())),
        ("lossy", GitReply::Ok(b"/a\xff\n".to_vec()), Ok("/a\u{fffd}".into())),
        ("empty", GitReply::Ok(vec![b'\n']), Err(VcsError::Failed("empty answer".into()))),
        ("refusal", refusal(), Err(denied())),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(reply))]);
        let env = [("GIT_OPTIONAL_LOCKS", Some("0"))];
        assert_eq!(git_top_level(&run, GitEnvPolicy::Lifecycle, Path::new("sub"), &env), expected, "{row}");
        let [GitAsked::Reply(req)] = &run.asked()[..] else { panic!("{row}") };
        check(row, req, "sub", TOP, GitLimit::Bounded, true);
    }
}
