use super::git_stored_file_size;
use ccvcslib_data::{GitEnvPolicy::Hook, Revision, VcsError};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
#[cfg(unix)]
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

#[test]
fn stored_file_size_requests_and_answers() {
    let dir = Path::new("repo");
    let path = Path::new("file");
    let revision = Revision("0123456789abcdef0123456789abcdef01234567".into());
    let missing = b"0123456789abcdef0123456789abcdef01234567:file missing\0".as_slice();
    for (name, record, listing, expected) in [
        ("large blob", b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa blob 4294967296\0".as_slice(), None, Ok(Some(4294967296))),
        ("absent", missing, Some(b"".as_slice()), Ok(None)),
        ("file", missing, Some(b"100644 blob aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\tfile\0".as_slice()),
            Err(VcsError::Failed("blob not in store".into()))),
        ("executable", missing, Some(b"100755 blob aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\tfile\0".as_slice()),
            Err(VcsError::Failed("blob not in store".into()))),
        ("link", missing, Some(b"120000 blob aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\tfile\0".as_slice()),
            Err(VcsError::Failed("blob not in store".into()))),
        ("folder", missing, Some(b"040000 tree aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\tfile\0".as_slice()),
            Err(VcsError::Failed("not a file".into()))),
        ("submodule", missing, Some(b"160000 commit aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\tfile\0".as_slice()),
            Err(VcsError::Failed("not a file".into()))),
        ("tree", b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa tree 4\0", None, Err(VcsError::Failed("not a file".into()))),
        ("commit", b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa commit 9\0", None, Err(VcsError::Failed("not a file".into()))),
        ("malformed", b"garbage\0", None, Err(VcsError::Failed("cat-file: unreadable record".into()))),
    ] {
        let mut script = vec![GitScripted::Reply(Ok(GitReply::Ok(record.to_vec())))];
        if let Some(bytes) = listing {
            script.push(GitScripted::Reply(Ok(GitReply::Ok(bytes.to_vec()))));
        }
        let run = ScriptedGitRun::new(script);
        assert_eq!(git_stored_file_size(&run, Hook, dir, &revision, path), expected, "{name}");
        let asked = run.asked();
        assert_eq!(asked.len(), 1 + usize::from(listing.is_some()), "{name}");
        let GitAsked::Reply(req) = &asked[0] else { panic!("{name}: {asked:?}") };
        assert_eq!(req.limit, GitLimit::Bounded, "{name}");
        assert_eq!(req.args, ["-c", "diff.autoRefreshIndex=false", "cat-file", "--batch-check", "-Z"], "{name}");
        if listing.is_some() {
            let GitAsked::Reply(tree) = &asked[1] else { panic!("{name}: {asked:?}") };
            assert_eq!(tree.limit, GitLimit::Bounded, "{name}");
            assert!(tree.args.iter().any(|arg| arg == "ls-tree"), "{name}");
        }
    }
    for (name, path, input) in [
        ("newline", Path::new("a\nb"), b"0123456789abcdef0123456789abcdef01234567:a\nb\0".as_slice()),
        ("nested", Path::new("dir/file"), b"0123456789abcdef0123456789abcdef01234567:dir/file\0"),
        #[cfg(unix)]
        ("non-UTF-8", Path::new(std::ffi::OsStr::from_bytes(b"\xff")), b"0123456789abcdef0123456789abcdef01234567:\xff\0"),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(GitReply::Ok(
            b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa blob 42\0".to_vec(),
        )))]);
        assert_eq!(git_stored_file_size(&run, Hook, dir, &revision, path), Ok(Some(42)), "{name}");
        let asked = run.asked();
        let [GitAsked::Reply(req)] = asked.as_slice() else { panic!("{name}: {asked:?}") };
        assert_eq!(req.cwd, dir, "{name}");
        assert_eq!(req.policy, Hook, "{name}");
        assert_eq!(req.stdin.as_deref(), Some(input), "{name}");
        assert_eq!(req.env, [
            ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
            ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
            ("GIT_ADVICE".into(), Some("0".into())),
            ("GIT_NO_LAZY_FETCH".into(), Some("1".into())),
        ], "{name}");
    }
    let malformed = Revision("abcd".into());
    for (name, id, path, message) in [
        ("malformed revision", &malformed, path, "not a revision id"),
        ("revision before path", &malformed, Path::new(""), "not a revision id"),
        ("empty path", &revision, Path::new(""), "not a usable tree path: \"\""),
        ("parent path", &revision, Path::new("../x"), "not a usable tree path: \"../x\""),
    ] {
        let idle = ScriptedGitRun::new(vec![]);
        assert_eq!(git_stored_file_size(&idle, Hook, dir, id, path), Err(VcsError::Failed(message.into())), "{name}");
        assert!(idle.asked().is_empty(), "{name}");
    }
}
