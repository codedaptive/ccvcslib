// codechi:test zut
use super::path_contents_at;
use ccvcslib_data::{GitEnvPolicy, PathContent::*, VcsError};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitFiles, ScriptedGitRun, ScriptedPath};
use std::path::Path;

#[test]
fn batches_only_paths_needing_hashes() {
    let mixed: &[&[u8]] = &[b"a\n", b"gone", b"dir", b"link"];
    for (paths, reply, expected) in [
        (&[][..], None, Ok(vec![])),
        (&mixed[1..3], None, Ok(vec![Missing, Folder])),
        (mixed, Some(GitReply::Ok(b"abc\ndef\n".to_vec())),
            Ok(vec![Id("abc".into()), Missing, Folder, Id("def".into())])),
        (mixed, Some(GitReply::Ok(b"abc\n".to_vec())),
            Err(VcsError::Failed("hash-object printed 1 ids for 2 paths".into()))),
        (mixed, Some(GitReply::Failed("unreadable".into())), Err(VcsError::Failed("unreadable".into()))),
        #[cfg(not(unix))]
        (&[b"\xff".as_slice()][..], None, Err(VcsError::Failed("path is not valid UTF-8: \\xff".into()))),
    ] {
        let top = Path::new("work");
        let files = ScriptedGitFiles::new(vec![
            ("work/a\n".into(), ScriptedPath::File(vec![])),
            ("work/dir".into(), ScriptedPath::Folder(vec![])),
            ("work/link".into(), ScriptedPath::Link("dir".into())),
        ], None);
        let run = ScriptedGitRun::new(reply.clone().map(|r| GitScripted::Reply(Ok(r))).into_iter().collect());
        assert_eq!(path_contents_at(&run, &files, GitEnvPolicy::Hook, top, paths), expected, "{paths:?} {reply:?}");
        let calls = run.asked();
        if reply.is_none() {
            assert!(calls.is_empty());
            continue;
        }
        let [GitAsked::Reply(request)] = calls.as_slice() else { panic!("{calls:?}") };
        assert_eq!(request.cwd, top);
        assert_eq!(request.args, ["-c", "diff.autoRefreshIndex=false", "hash-object", "--stdin-paths"]);
        assert_eq!(request.stdin, Some(b"\"a\\012\"\n\"link\"\n".to_vec()));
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
