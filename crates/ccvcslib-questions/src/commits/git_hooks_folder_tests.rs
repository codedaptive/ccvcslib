// codechi:test zut
use crate::git_hooks_folder;
use ccvcslib_data::{GitEnvPolicy::Lifecycle, HooksFolder, VcsError, VcsFailure};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn git_hooks_folder_contract() {
    let exit = |status| GitReply::Exit { status: Some(status), stderr: "bad".into(), signal: None, args: vec![] };
    for (case, reply, expected) in [
        ("value", GitReply::Ok(b"relative \n\n".to_vec()), Ok(Some("relative \n".into()))),
        ("empty", GitReply::Ok(vec![b'\n']), Ok(Some(String::new()))),
        ("no LF", GitReply::Ok(b"dir".to_vec()), Ok(Some("dir".into()))),
        ("unset", exit(1), Ok(None)),
        ("error", exit(2), Err(VcsError::Failed(VcsFailure::new("bad", Some(2))))),
        ("encoding", GitReply::Ok(vec![255]), Err(VcsError::Failed("answer is not UTF-8".into()))),
    ] {
        let run = ScriptedGitRun::new(vec![
            GitScripted::Reply(Ok(GitReply::Ok(b"/repo/hooks\n".to_vec()))), GitScripted::Reply(Ok(reply)),
        ]);
        let answer = git_hooks_folder(&run, Lifecycle, Path::new("repo"));
        assert_eq!(answer, expected.map(|configured| HooksFolder { folder: "/repo/hooks".into(), configured }), "{case}");
        let [GitAsked::Reply(folder), GitAsked::Reply(config)] = &run.asked()[..] else { panic!("{case}") };
        assert_eq!(folder.args, ["-c", "diff.autoRefreshIndex=false", "rev-parse", "--path-format=absolute", "--git-path", "hooks"], "{case}");
        assert_eq!(config.args, ["-c", "diff.autoRefreshIndex=false", "config", "--get", "core.hooksPath"], "{case}");
        for req in [folder, config] {
            assert_eq!(req.cwd, Path::new("repo"), "{case}");
            assert_eq!(req.policy, Lifecycle, "{case}");
            assert_eq!(req.limit, GitLimit::Bounded, "{case}");
            assert!(req.stdin.is_none() && req.control.is_none(), "{case}");
            assert_eq!(req.env, [
                ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
                ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
                ("GIT_ADVICE".into(), Some("0".into())),
                ("GIT_NO_LAZY_FETCH".into(), Some("1".into())),
            ], "{case}");
        }
    }
}
