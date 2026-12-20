// codechi:test zut
use crate::git_sparse_off;
use ccvcslib_data::{GitEnvPolicy::Lifecycle, VcsError};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitFiles, ScriptedGitRun};
use std::ffi::OsString;
use std::path::Path;

#[test]
fn git_sparse_off_requests() {
    let dir = Path::new("copy");
    for (row, script, expected) in [
        ("lock failure", vec![GitScripted::LockPaths(Err(VcsError::NotAWorkingCopy))], VcsError::NotAWorkingCopy),
        ("index failure", vec![
            GitScripted::LockPaths(Ok(vec![])),
            GitScripted::Reply(Ok(GitReply::Unavailable)),
        ], VcsError::Unavailable),
    ] {
        let count = script.len();
        let run = ScriptedGitRun::new(script);
        let files = ScriptedGitFiles::new(vec![], None);
        assert_eq!(git_sparse_off(&run, &files, Lifecycle, dir), Err(expected), "{row}");
        assert!(files.asked().is_empty(), "{row}");
        let asked = run.asked();
        assert_eq!(asked.len(), count, "{row}");
        let [GitAsked::LockPaths(l), rest @ ..] = asked.as_slice() else { panic!("{row}") };
        assert_eq!((&*l.dir, l.policy), (dir, Lifecycle), "{row}");
        assert!(l.index && l.refs.is_empty() && !l.shallow && l.config && l.config_worktree, "{row}");
        if count == 2 {
            let [GitAsked::Reply(read)] = rest else { panic!("{row}") };
            assert_eq!((&*read.cwd, read.policy, read.limit), (dir, Lifecycle, GitLimit::Bounded), "{row}");
            assert!(read.stdin.is_none() && read.control.is_none(), "{row}");
            assert_eq!(
                read.args,
                ["-c", "diff.autoRefreshIndex=false", "rev-parse", "--git-path", "index"].map(OsString::from),
                "{row}"
            );
            assert_eq!(read.env, [
                ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
                ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())), ("GIT_ADVICE".into(), Some("0".into())),
            ], "{row}");
        }
    }
}
