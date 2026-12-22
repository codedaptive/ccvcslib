// codechi:test zut
use crate::git_choose_paths;
use ccvcslib_data::{GitEnvPolicy::Lifecycle, VcsError, VcsFailure};
use ccvcslib_run_api::{
    GitAsked::*, GitFilesAsked, GitLimit, GitReply, GitRequest, GitScripted, ScriptedGitFiles, ScriptedGitRun, ScriptedPath,
};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

#[test]
fn git_choose_paths_requests() {
    let dir = Path::new("copy");
    for (paths, message) in [
        (vec!["d", ""], r#"not a usable path: """#),
        (vec!["bad\npath"], r#"not a usable path: "bad\npath""#),
        (vec!["-d"], r#"not a usable path: "-d""#),
    ] {
        let paths: Vec<String> = paths.into_iter().map(String::from).collect();
        let run = ScriptedGitRun::new(vec![]);
        let files = ScriptedGitFiles::new(vec![], None);
        assert_eq!(git_choose_paths(&run, &files, Lifecycle, dir, &paths), Err(VcsError::Failed(message.into())), "{paths:?}");
        assert!(run.asked().is_empty() && files.asked().is_empty(), "{paths:?}");
    }
    let refused = GitReply::Exit { status: Some(128), stderr: "refused\n".into(), args: vec![], signal: None };
    for (row, exists, set, expected, count) in [
        ("index present", true, GitReply::Ok(vec![]), Ok(()), 4),
        ("index absent", false, GitReply::Ok(vec![]), Ok(()), 6),
        ("set refused", false, refused, Err(VcsError::Failed(VcsFailure::new("refused", Some(128)))), 3),
    ] {
        let index = PathBuf::from("copy/admin/index");
        let tree = if exists { vec![(index.clone(), ScriptedPath::File(vec![]))] } else { vec![] };
        let files = ScriptedGitFiles::new(tree, None);
        let run = ScriptedGitRun::new(vec![
            GitScripted::LockPaths(Ok(vec!["index.lock".into()])),
            GitScripted::LocksLeft(vec![]),
            GitScripted::Reply(Ok(set)),
            GitScripted::Reply(Ok(GitReply::Ok(b"admin/index\n".to_vec()))),
            GitScripted::LocksLeft(vec![]),
            GitScripted::Reply(Ok(GitReply::Ok(vec![]))),
        ]);
        assert_eq!(git_choose_paths(&run, &files, Lifecycle, dir, &["a b".into(), "c".into()]), expected, "{row}");
        let asked = run.asked();
        assert_eq!(asked.len(), count, "{row}");
        let [LockPaths(l), LocksLeftAfter(paths), Reply(set), rest @ ..] = asked.as_slice() else { panic!("{row}") };
        assert_eq!((&*l.dir, l.policy), (dir, Lifecycle), "{row}");
        assert!(l.index && l.refs.is_empty() && !l.shallow && !l.config && !l.config_worktree, "{row}");
        assert_eq!(paths, &[PathBuf::from("index.lock")], "{row}");
        assert_request(row, set, ["sparse-checkout", "set", "--cone", "--", "a b", "c"]);
        if expected.is_err() {
            assert!(files.asked().is_empty(), "{row}");
            continue;
        }
        assert_eq!(files.asked(), [GitFilesAsked::Exists(index)], "{row}");
        let [Reply(read), tail @ ..] = rest else { panic!("{row}") };
        assert_request(row, read, ["-c", "diff.autoRefreshIndex=false", "rev-parse", "--git-path", "index"]);
        if !exists {
            let [LocksLeftAfter(locks), Reply(fill)] = tail else { panic!("{row}") };
            assert_eq!(locks, paths, "{row}");
            assert_request(row, fill, ["read-tree", "-m", "-u", "HEAD"]);
        }
    }
}

fn assert_request<const N: usize>(row: &str, request: &GitRequest, args: [&str; N]) {
    assert_eq!(request.args, args.map(OsString::from), "{row}");
    assert_eq!(request.cwd, Path::new("copy"), "{row}");
    assert_eq!((request.policy, request.limit), (Lifecycle, GitLimit::Unlimited), "{row}");
    assert!(request.stdin.is_none() && request.control.is_none(), "{row}");
    assert_eq!(request.env, [
        ("GIT_LITERAL_PATHSPECS".into(), Some("1".into())),
        ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
        ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
        ("GIT_ADVICE".into(), Some("0".into())),
    ], "{row}");
}
