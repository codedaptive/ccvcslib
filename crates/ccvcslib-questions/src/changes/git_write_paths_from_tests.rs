// codechi:test zut
use crate::changes::git_check_tree_tests::*;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use ccvcslib_run_api::{GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn working_copy_run_restore() {
    let failed = |msg: &str| Err(VcsError::Failed(msg.into()));
    for (row, tree, paths, expected) in [
        ("short", "abc123", vec!["file"], failed("not a revision id")),
        ("short empty", "abc123", vec![], failed("not a revision id")),
        ("empty path", TREE, vec!["file", ""], failed("not a usable path: \"\"")),
        ("nul", TREE, vec!["a\0b"], failed("not a usable path: \"a\\0b\"")),
        ("empty list", TREE, vec![], Ok(())),
        ("missing", TREE, vec!["*"], failed("not in tree: *")),
        ("restore", TREE, vec!["*"], Ok(())),
        ("exit", TREE, vec!["*"], Err(VcsError::NotAWorkingCopy)),
    ] {
        let script = match row {
            "empty list" => vec![stdout(b"tree")],
            "missing" => vec![stdout(b"tree"), stdout(b"")],
            "restore" | "exit" => vec![stdout(b"tree"), stdout(b"040000 tree bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\t*\0"),
                stdout(b""), GitScripted::LockPaths(Ok(vec!["held".into()])), GitScripted::LocksLeft(vec![]),
                if row == "exit" { exit(128, "not a git repository") } else { stdout(b"") }],
            _ => vec![],
        };
        let count = script.len();
        let run = ScriptedGitRun::new(script);
        let paths = paths.into_iter().map(String::from).collect::<Vec<_>>();
        let answer = crate::git_write_paths_from(&run, GitEnvPolicy::Lifecycle, Path::new("repo"), &Revision(tree.into()), &paths);
        assert_eq!(answer, expected, "{row}");
        let asked = run.asked();
        assert_eq!(asked.len(), count, "{row}");
        if count == 0 { continue; }
        request(row, &asked[0], &["-c", "diff.autoRefreshIndex=false", "cat-file", "-t", "--end-of-options", TREE], STORED, None);
        if count == 1 { continue; }
        let env = [STORED, &[("GIT_LITERAL_PATHSPECS", "1")]].concat();
        request(row, &asked[1], &["-c", "diff.autoRefreshIndex=false", "ls-tree", "-z", TREE, "--", "*"], &env, None);
        if count == 2 { continue; }
        request(row, &asked[2], &["-c", "diff.autoRefreshIndex=false", "ls-tree", "-r", "-z", TREE, "--", "*"],
            &[env.as_slice(), &[("GIT_NO_LAZY_FETCH", "1")]].concat(), None);
        lock(row, &asked[3..], false);
        request(row, &asked[5], &["restore", "--overlay", "--source=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "--staged", "--worktree", "--", "*"], &env, None);
    }
}
