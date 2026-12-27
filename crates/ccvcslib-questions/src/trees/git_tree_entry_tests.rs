// codechi:test zut
use crate::git_tree_entry;
use ccvcslib_data::{GitEnvPolicy::Lifecycle, Revision, RevisionEntryKind, TreeEntry, VcsError};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn git_tree_entry_requests_and_answers() {
    let tree = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let ask = |run: &ScriptedGitRun, id: &str, path: &Path| {
        git_tree_entry(run, Lifecycle, Path::new("repo"), &Revision(id.into()), path)
    };
    for (id, path, message) in [
        ("abcd", "file", "not a revision id"),
        ("HEAD", "file", "not a revision id"),
        ("--all", "file", "not a revision id"),
        (tree, "", "not a usable tree path: \"\""),
        (tree, "a/", "not a usable tree path: \"a/\""),
        (tree, "../x", "not a usable tree path: \"../x\""),
        (tree, "a\0b", "not a usable tree path: \"a\\0b\""),
    ] {
        let run = ScriptedGitRun::new(vec![]);
        assert_eq!(ask(&run, id, Path::new(path)), Err(VcsError::Failed(message.into())));
        assert!(run.asked().is_empty());
    }
    for (id, path) in [(tree, "dir/"), (tree, "x\0y")] {
        let run = ScriptedGitRun::new(vec![]);
        assert!(matches!(ask(&run, id, Path::new(path)), Err(VcsError::Failed(e)) if e.exit_status.is_none()));
        assert!(run.asked().is_empty());
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt;
        let run = ScriptedGitRun::new(vec![]);
        let path = std::ffi::OsString::from_wide(&[0xd800]);
        assert!(matches!(ask(&run, tree, Path::new(&path)), Err(VcsError::Failed(_))));
        assert!(run.asked().is_empty());
    }
    let id = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    let link = TreeEntry { id: Revision(id.into()), kind: RevisionEntryKind::Link };
    for (reply, expected) in [
        (GitReply::Ok(format!("120000 blob {id}\t-*\0").into_bytes()), Ok(Some(link))),
        (GitReply::Ok(vec![]), Ok(None)),
        (GitReply::Exit { status: Some(128), stderr: "bad".into(), args: vec![], signal: None }, Err(Some(128))),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(reply))]);
        let result = ask(&run, tree, Path::new("-*"));
        assert_eq!(result.map_err(|e| match e { VcsError::Failed(f) => f.exit_status, _ => panic!() }), expected);
        let [GitAsked::Reply(req)] = &run.asked()[..] else { panic!() };
        assert_eq!(req.args, ["-c", "diff.autoRefreshIndex=false", "ls-tree", "-z", "--full-tree", "--end-of-options", tree, "--", "-*"]);
        assert_eq!(req.limit, GitLimit::Bounded);
        assert_eq!(req.stdin, None);
        assert_eq!(req.env, [
            ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())), ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
            ("GIT_ADVICE".into(), Some("0".into())), ("GIT_LITERAL_PATHSPECS".into(), Some("1".into())),
            ("GIT_NO_LAZY_FETCH".into(), Some("1".into())),
        ]);
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let path = std::ffi::OsStr::from_bytes(b"raw\xff");
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(GitReply::Ok(vec![])))]);
        assert_eq!(ask(&run, tree, Path::new(path)), Ok(None));
        let [GitAsked::Reply(req)] = &run.asked()[..] else { panic!() };
        assert_eq!(req.args[8].as_bytes(), b"raw\xff");
    }
}
