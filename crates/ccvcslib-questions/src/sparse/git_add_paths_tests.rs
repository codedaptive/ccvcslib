// codechi:test zut
use crate::git_add_paths;
use ccvcslib_data::{GitEnvPolicy::Lifecycle, VcsError, VcsFailure};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

#[test]
fn git_add_paths_requests() {
    let dir = Path::new("copy");
    for (paths, message) in [
        (vec!["e", ""], r#"not a usable path: """#),
        (vec!["bad\rpath"], r#"not a usable path: "bad\rpath""#),
        (vec!["--all"], r#"not a usable path: "--all""#),
    ] {
        let paths: Vec<String> = paths.into_iter().map(String::from).collect();
        let run = ScriptedGitRun::new(vec![]);
        assert_eq!(git_add_paths(&run, Lifecycle, dir, &paths), Err(VcsError::Failed(message.into())), "{paths:?}");
        assert!(run.asked().is_empty(), "{paths:?}");
    }
    let refused = GitReply::Exit { status: Some(128), stderr: "refused\n".into(), args: vec![], signal: None };
    for (row, reply, expected) in [
        ("add", GitReply::Ok(vec![]), Ok(())),
        ("refusal", refused, Err(VcsError::Failed(VcsFailure::new("refused", Some(128))))),
    ] {
        let run = ScriptedGitRun::new(vec![
            GitScripted::LockPaths(Ok(vec!["index.lock".into()])),
            GitScripted::LocksLeft(vec![]),
            GitScripted::Reply(Ok(reply)),
        ]);
        assert_eq!(git_add_paths(&run, Lifecycle, dir, &["a b".into(), "c".into()]), expected, "{row}");
        let asked = run.asked();
        let [GitAsked::LockPaths(l), GitAsked::LocksLeftAfter(paths), GitAsked::Reply(add)] = asked.as_slice() else {
            panic!("{row}: {asked:?}");
        };
        assert_eq!((&*l.dir, l.policy), (dir, Lifecycle), "{row}");
        assert!(l.index && l.refs.is_empty() && !l.shallow && !l.config && !l.config_worktree, "{row}");
        assert_eq!(paths, &[PathBuf::from("index.lock")], "{row}");
        assert_eq!(add.args, ["sparse-checkout", "add", "--", "a b", "c"].map(OsString::from), "{row}");
        assert_eq!((&*add.cwd, add.policy, add.limit), (dir, Lifecycle, GitLimit::Unlimited), "{row}");
        assert!(add.stdin.is_none() && add.control.is_none(), "{row}");
        assert_eq!(add.env, [
            ("GIT_LITERAL_PATHSPECS".into(), Some("1".into())), ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
            ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())), ("GIT_ADVICE".into(), Some("0".into())),
        ], "{row}");
    }
}
