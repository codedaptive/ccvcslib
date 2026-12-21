// codechi:test zut
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::ffi::OsString;
use std::path::Path;

pub(crate) const TREE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
pub(crate) const STORED: &[(&str, &str)] = &[
    ("GIT_NO_REPLACE_OBJECTS", "1"), ("GIT_GRAFT_FILE", "/dev/null"), ("GIT_ADVICE", "0"),
];

pub(crate) fn stdout(bytes: &[u8]) -> GitScripted {
    GitScripted::Reply(Ok(GitReply::Ok(bytes.to_vec())))
}

pub(crate) fn exit(code: i32, message: &str) -> GitScripted {
    GitScripted::Reply(Ok(GitReply::Exit {
        status: Some(code), stderr: message.into(), args: vec![], signal: None,
    }))
}

pub(crate) fn request(row: &str, asked: &GitAsked, args: &[&str], env: &[(&str, &str)], stdin: Option<&[u8]>) {
    let GitAsked::Reply(r) = asked else { panic!("{row}: {asked:?}") };
    assert_eq!(r.cwd, Path::new("repo"), "{row}");
    assert_eq!(r.policy, GitEnvPolicy::Lifecycle, "{row}");
    assert_eq!(r.limit, GitLimit::Unlimited, "{row}");
    assert_eq!(r.args, args.iter().map(OsString::from).collect::<Vec<_>>(), "{row}");
    assert_eq!(r.stdin.as_deref(), stdin, "{row}");
    assert_eq!(r.env.iter().map(|(k,v)| (k.as_str(), v.as_deref().unwrap())).collect::<Vec<_>>(), env, "{row}");
    assert!(r.control.is_none(), "{row}");
}

pub(crate) fn lock(row: &str, asked: &[GitAsked], shallow: bool) {
    let [GitAsked::LockPaths(r), GitAsked::LocksLeftAfter(paths), ..] = asked else { panic!("{row}") };
    assert_eq!(r.dir, Path::new("repo"), "{row}");
    assert_eq!(r.policy, GitEnvPolicy::Lifecycle, "{row}");
    assert_eq!((r.index, r.shallow), (!shallow, shallow), "{row}");
    assert!(r.refs.is_empty() && !r.config && !r.config_worktree && r.control.is_none(), "{row}");
    assert_eq!(paths, &[Path::new("held")], "{row}");
}

#[test]
fn working_copy_run_tree_check() {
    for (row, id, script, expected) in [
        ("empty", "", vec![], Err(VcsError::Failed("not a revision id".into()))),
        ("short", "abc", vec![], Err(VcsError::Failed("not a revision id".into()))),
        ("tree", TREE, vec![stdout(b"tree\n")], Ok(())),
        ("commit", TREE, vec![stdout(b"commit\n")], Err(VcsError::Failed("not a tree id".into()))),
        ("exit", TREE, vec![exit(128, "not a git repository")], Err(VcsError::NotAWorkingCopy)),
    ] {
        let run = ScriptedGitRun::new(script);
        let answer = crate::git_check_tree(&run, GitEnvPolicy::Lifecycle, Path::new("repo"), &Revision(id.into()));
        assert_eq!(answer, expected, "{row}");
        if id != TREE {
            assert!(run.asked().is_empty(), "{row}");
            continue;
        }
        request(row, &run.asked()[0], &["-c", "diff.autoRefreshIndex=false", "cat-file", "-t", "--end-of-options", TREE], STORED, None);
    }
}
