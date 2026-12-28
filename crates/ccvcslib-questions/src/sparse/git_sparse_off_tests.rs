// codechi:test zut
use crate::git_sparse_off;
use ccvcslib_data::{GitEnvPolicy::Lifecycle, VcsError};
use ccvcslib_run_api::{GitAsked, GitFilesAsked, GitLimit, GitReply, GitScripted, ScriptedGitFiles, ScriptedGitRun, ScriptedPath};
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

#[test]
fn sparse_off_fills_before_disabling_and_stops_on_install_failure() {
    use GitFilesAsked::*;
    let root = Path::new(if cfg!(windows) { "C:/work" } else { "/work" });
    let dir = Path::new("copy");
    let index = dir.join(".git/index");
    let folder = root.join(dir).join(".git");
    let lock = folder.join("index.lock");
    let lock_text = format!("{}.lock", root.join(&index).display());
    let private = folder.join("ccvcslib-fill-0.index");
    let files = ScriptedGitFiles::new(vec![(lock.clone(), ScriptedPath::File(vec![]))], None)
        .with_cwd(root.into()).with_temp_dir(root.into());
    let run = ScriptedGitRun::new(vec![
        GitScripted::LockPaths(Ok(vec![])),
        GitScripted::Reply(Ok(GitReply::Ok(b".git/index\n".to_vec()))),
        GitScripted::Reply(Ok(GitReply::Ok(vec![]))),
        GitScripted::Reply(Ok(GitReply::Ok(vec![]))),
    ]);
    assert_eq!(git_sparse_off(&run, &files, Lifecycle, dir), Err(VcsError::Failed(
        format!("{lock_text} exists: another git holds the index lock").into(),
    )));
    let asked = run.asked();
    let [GitAsked::LockPaths(_), GitAsked::Reply(read), GitAsked::Reply(tree), GitAsked::Reply(checkout)] =
        asked.as_slice() else { panic!("{asked:?}") };
    assert_eq!(read.args, ["-c", "diff.autoRefreshIndex=false", "rev-parse", "--git-path", "index"]);
    assert_eq!(tree.args, ["read-tree", "--reset", "--no-sparse-checkout", "HEAD"]);
    assert_eq!(checkout.args, ["checkout-index", "-a", "-f", "-u", "--ignore-skip-worktree-bits"]);
    assert_eq!(files.asked(), [
        Exists(index.clone()), Absolute(index), FreshName(folder.clone(), "ccvcslib-fill".into()),
        Kind(private.clone(), false), CreateNew(lock), RemoveFile(private),
        RemoveFile(folder.join("ccvcslib-fill-0.index.lock")),
    ]);
}

#[test]
fn sparse_off_disables_a_partial_copy_with_an_existing_index() {
    for (row, dir, reply, relative) in [
        ("top", Path::new("copy"), ".git/index\n", ".git/index"),
        ("subfolder", Path::new("copy/d"), "../.git/index\n", "../.git/index"),
    ] {
        let index = dir.join(relative);
        let files = ScriptedGitFiles::new(vec![
            ("copy".into(), ScriptedPath::Folder(vec![])), (dir.into(), ScriptedPath::Folder(vec![])),
            ("copy/.git".into(), ScriptedPath::Folder(vec![])), ("copy/.git/index".into(), ScriptedPath::File(vec![])),
        ], None);
        let run = ScriptedGitRun::new(vec![
            GitScripted::LockPaths(Ok(vec!["held".into()])),
            GitScripted::Reply(Ok(GitReply::Ok(reply.as_bytes().to_vec()))),
            GitScripted::Reply(Ok(GitReply::Ok(b"true\n".to_vec()))),
            GitScripted::LocksLeft(vec![]),
            GitScripted::Reply(Ok(GitReply::Ok(vec![]))),
        ]);
        assert_eq!(git_sparse_off(&run, &files, Lifecycle, dir), Ok(()), "{row}");
        assert_eq!(files.asked(), [GitFilesAsked::Exists(index)], "{row}");
        let asked = run.asked();
        let [GitAsked::LockPaths(lock), GitAsked::Reply(read), GitAsked::Reply(config),
            GitAsked::LocksLeftAfter(paths), GitAsked::Reply(disable)] = asked.as_slice() else { panic!("{row}: {asked:?}") };
        assert_eq!(lock.dir, dir, "{row}");
        assert_eq!(paths, &[Path::new("held")], "{row}");
        assert_eq!(read.args, ["-c", "diff.autoRefreshIndex=false", "rev-parse", "--git-path", "index"], "{row}");
        assert_eq!(config.args, ["-c", "diff.autoRefreshIndex=false", "config", "--type=bool", "--get", "core.sparseCheckout"], "{row}");
        assert_eq!(disable.args, ["sparse-checkout", "disable"], "{row}");
        for (r, limit) in [(read, GitLimit::Bounded), (config, GitLimit::Bounded), (disable, GitLimit::Unlimited)] {
            assert_eq!((&*r.cwd, r.policy, r.limit), (dir, Lifecycle, limit), "{row}");
            assert!(r.stdin.is_none() && r.control.is_none(), "{row}");
            assert_eq!(r.env, [
                ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
                ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())), ("GIT_ADVICE".into(), Some("0".into())),
            ], "{row}");
        }
    }
}
