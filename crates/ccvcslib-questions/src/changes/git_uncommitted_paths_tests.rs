// codechi:test zut
use super::git_uncommitted_paths;
use super::staged_listing_tests::script;
use ccvcslib_data::{GitEnvPolicy, PathContent, UncommittedPath, VcsError, VcsFailure};
use ccvcslib_run_api::ScriptedPath;
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitFiles, ScriptedGitRun};
use std::ffi::OsStr;
#[cfg(unix)]
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

#[test]
fn reads_status_before_looking_up_the_top() {
    for (reply, expected) in [
        (GitReply::Ok(vec![]), Ok(vec![])),
        (GitReply::Exit { status: Some(128), stderr: "fatal: not a git repository".into(), args: vec![], signal: None },
            Err(VcsError::NotAWorkingCopy)),
        (GitReply::Exit { status: Some(1), stderr: "bad index".into(), args: vec![], signal: None },
            Err(VcsError::Failed(VcsFailure::new("bad index", Some(1))))),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(reply.clone()))]);
        let files = ScriptedGitFiles::new(vec![], None);
        let dir = Path::new("sub");
        assert_eq!(git_uncommitted_paths(&run, &files, GitEnvPolicy::Hook, dir), expected, "{reply:?}");
        assert!(files.asked().is_empty());
        let calls = run.asked();
        let [GitAsked::Reply(request)] = calls.as_slice() else { panic!("{calls:?}") };
        assert_eq!(request.cwd, dir);
        assert_eq!(request.args, [
            "-c", "diff.autoRefreshIndex=false", "status", "--porcelain=v1", "-z", "--untracked-files=all",
            "--no-renames", "--", ".",
        ]);
        assert_eq!(request.stdin, None);
        assert_eq!(request.policy, GitEnvPolicy::Hook);
        assert_eq!(request.limit, GitLimit::Bounded);
        assert!(request.control.is_none());
        assert_eq!(request.env, [
            ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
            ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
            ("GIT_ADVICE".into(), Some("0".into())),
            ("GIT_NO_LAZY_FETCH".into(), Some("1".into())),
        ]);
    }
}

#[test]
fn hashes_present_paths_and_preserves_raw_names_and_failures() {
    let denied = "fatal: could not open 'secret.txt' for reading: Permission denied";
    let identified = |path: &[u8], id: &str| UncommittedPath {
        path: path.to_vec(), content: PathContent::Id(id.into()),
    };
    for (status, present, stdin, reply, expected) in [
        (
            &b"?? \"quoted\0?? back\\slash\0?? carriage\rreturn\0?? line\nfeed\0?? trailing\r\0"[..],
            ["\"quoted", "back\\slash", "carriage\rreturn", "line\nfeed", "trailing\r"].map(OsStr::new).to_vec(),
            &b"\"\\\"quoted\"\n\"back\\\\slash\"\n\"carriage\\015return\"\n\"line\\012feed\"\n\"trailing\\015\"\n"[..],
            GitReply::Ok(b"aaaa\nbbbb\ncccc\ndddd\neeee\n".to_vec()),
            Ok(vec![
                identified(b"\"quoted", "aaaa"),
                identified(b"back\\slash", "bbbb"),
                identified(b"carriage\rreturn", "cccc"),
                identified(b"line\nfeed", "dddd"),
                identified(b"trailing\r", "eeee"),
            ]),
        ),
        (
            b" M secret.txt\0", vec![OsStr::new("secret.txt")], b"\"secret.txt\"\n",
            GitReply::Exit { status: Some(128), stderr: denied.into(), args: vec![], signal: None },
            Err(VcsError::Failed(VcsFailure::new(denied, Some(128)))),
        ),
        #[cfg(unix)]
        (
            b"?? caf\xe9.ts\0", vec![OsStr::from_bytes(b"caf\xe9.ts")], b"\"caf\xe9.ts\"\n",
            GitReply::Ok(b"cafe\n".to_vec()),
            Ok(vec![identified(b"caf\xe9.ts", "cafe")]),
        ),
        #[cfg(unix)]
        (
            b" D caf\xe9.ts\0 M b.ts\0", vec![OsStr::new("b.ts")], b"\"b.ts\"\n",
            GitReply::Ok(b"abcd\n".to_vec()),
            Ok(vec![
                identified(b"b.ts", "abcd"),
                UncommittedPath { path: b"caf\xe9.ts".to_vec(), content: PathContent::Missing },
            ]),
        ),
    ] {
        let top = Path::new("/repo");
        let files = ScriptedGitFiles::new(
            present.iter().map(|name| (top.join(name), ScriptedPath::File(vec![]))).collect(), None,
        );
        let run = script(vec![GitReply::Ok(status.to_vec()), GitReply::Ok(b"/repo\n".to_vec()), reply]);
        assert_eq!(git_uncommitted_paths(&run, &files, GitEnvPolicy::Hook, Path::new("sub")), expected, "{present:?}");
        let calls = run.asked();
        let [GitAsked::Reply(_), GitAsked::Reply(root), GitAsked::Reply(hash)] = calls.as_slice()
        else { panic!("{calls:?}") };
        assert_eq!(root.args, ["-c", "diff.autoRefreshIndex=false", "rev-parse", "--show-toplevel"]);
        assert_eq!(hash.cwd, top);
        assert_eq!(hash.args, ["-c", "diff.autoRefreshIndex=false", "hash-object", "--stdin-paths"]);
        assert_eq!(hash.stdin.as_deref(), Some(stdin), "{present:?}");
    }
}
