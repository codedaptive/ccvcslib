// codechi:test zut
use crate::changes::git_check_tree_tests::*;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError, VcsFailure};
use ccvcslib_run_api::{GitAsked, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn working_copy_run_restore() {
    let failed = |msg: &str| Err(VcsError::Failed(msg.into()));
    let entry = || stdout(b"040000 tree bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\t*\0");
    let refused = || exit(128, "not a git repository");
    let restore = |listing, result| vec![
        stdout(b"tree"), listing, stdout(b""), GitScripted::LockPaths(Ok(vec!["held".into()])),
        GitScripted::LocksLeft(vec![]), result,
    ];
    for (row, dir, tree, paths, script, expected) in [
        ("short", "repo", "abc123", vec!["file"], vec![], failed("not a revision id")),
        ("short empty", "repo", "abc123", vec![], vec![], failed("not a revision id")),
        ("empty path", "repo", TREE, vec!["file", ""], vec![], failed("not a usable path: \"\"")),
        ("nul", "repo", TREE, vec!["a\0b"], vec![], failed("not a usable path: \"a\\0b\"")),
        ("empty list", "repo", TREE, vec![], vec![stdout(b"tree")], Ok(())),
        ("missing", "repo", TREE, vec!["*"], vec![stdout(b"tree"), stdout(b"")], failed("not in tree: *")),
        ("prefetch refused", "repo", TREE, vec!["*"], vec![stdout(b"tree"), entry(), refused()], Err(VcsError::NotAWorkingCopy)),
        ("fetch refused", "repo", TREE, vec!["*"], vec![
            stdout(b"tree"), stdout(b"100644 blob bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\t*\0"),
            stdout(b"100644 blob bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\t*\0"),
            stdout(b"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb missing\n"), stdout(b"remote.origin.promisor\ntrue\0"),
            GitScripted::LockPaths(Ok(vec!["held".into()])), GitScripted::LocksLeft(vec![]),
            exit(128, "fatal: 'origin' does not appear to be a git repository"),
        ], Err(VcsError::Failed(VcsFailure::new("fatal: 'origin' does not appear to be a git repository", Some(128))))),
        ("restore", "repo", TREE, vec!["*"], restore(entry(), stdout(b"")), Ok(())),
        ("subfolder", "repo/d", TREE, vec!["x"],
            restore(stdout(b"100644 blob bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\tx\0"), stdout(b"")), Ok(())),
        ("exit", "repo", TREE, vec!["*"], restore(entry(), refused()), Err(VcsError::NotAWorkingCopy)),
    ] {
        let count = script.len();
        let run = ScriptedGitRun::new(script);
        let paths = paths.into_iter().map(String::from).collect::<Vec<_>>();
        let answer = crate::git_write_paths_from(&run, GitEnvPolicy::Lifecycle, Path::new(dir), &Revision(tree.into()), &paths);
        assert_eq!(answer, expected, "{row}");
        let asked = run.asked();
        assert_eq!(asked.len(), count, "{row}");
        if dir == "repo/d" {
            assert_subfolder_restore(&asked);
            continue;
        }
        if count == 0 { continue; }
        request(row, &asked[0], &["-c", "diff.autoRefreshIndex=false", "cat-file", "-t", "--end-of-options", TREE], STORED, None);
        if count == 1 { continue; }
        let env = [STORED, &[("GIT_LITERAL_PATHSPECS", "1")]].concat();
        request(row, &asked[1], &["-c", "diff.autoRefreshIndex=false", "ls-tree", "-z", TREE, "--", "*"], &env, None);
        if count == 2 { continue; }
        request(row, &asked[2], &["-c", "diff.autoRefreshIndex=false", "ls-tree", "-r", "-z", TREE, "--", "*"],
            &[env.as_slice(), &[("GIT_NO_LAZY_FETCH", "1")]].concat(), None);
        if count == 3 { continue; }
        if count == 8 {
            lock(row, &asked[5..], true);
            request(row, &asked[7], &["-c", "fetch.negotiationAlgorithm=noop", "fetch", "--no-tags", "--no-write-fetch-head",
                "--recurse-submodules=no", "--filter=blob:none", "--stdin", "--end-of-options", "origin"],
                &env, Some(b"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\n"));
            continue;
        }
        lock(row, &asked[3..], false);
        request(row, &asked[5], &["restore", "--overlay", "--source=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "--staged", "--worktree", "--", "*"], &env, None);
    }
}

fn assert_subfolder_restore(asked: &[GitAsked]) {
    use GitAsked::{LockPaths, LocksLeftAfter, Reply};
    let [Reply(check), Reply(list), Reply(prefetch), LockPaths(lock), LocksLeftAfter(_), Reply(restore)] = asked
        else { panic!("subfolder: {asked:?}") };
    assert_eq!(lock.dir, Path::new("repo/d"));
    for request in [check, list, prefetch, restore] {
        assert_eq!(request.cwd, Path::new("repo/d"));
    }
    assert_eq!(list.args, ["-c", "diff.autoRefreshIndex=false", "ls-tree", "-z", TREE, "--", "x"]);
    assert_eq!(prefetch.args, ["-c", "diff.autoRefreshIndex=false", "ls-tree", "-r", "-z", TREE, "--", "x"]);
    assert_eq!(restore.args, ["restore", "--overlay", "--source=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "--staged", "--worktree", "--", "x"]);
}
