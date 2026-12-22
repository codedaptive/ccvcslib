// codechi:test zut
use crate::changes::git_check_tree_tests::*;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError, VcsFailure};
use ccvcslib_run_api::{GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn working_copy_run_prefetch() {
    let list = || stdout(b"100644 blob aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\tx\0\
                           100644 blob bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\ty\0");
    let missing = || stdout(b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa blob 4\nbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb missing\n");
    let fetch = |result| vec![list(), missing(), stdout(b"remote.origin.promisor\ntrue\0"),
        GitScripted::LockPaths(Ok(vec!["held".into()])), GitScripted::LocksLeft(vec![]), result];
    for (row, steps, expected) in [
        ("empty", vec![stdout(b"")], Ok(())),
        ("present", vec![list(), stdout(b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa blob 4\nbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb blob 3\n")], Ok(())),
        ("unset", vec![list(), missing(), exit(1, "")], Ok(())),
        ("disabled", vec![list(), missing(), stdout(b"remote.origin.promisor\nfalse\0")], Ok(())),
        ("bad remote", vec![list(), missing(), stdout(b"extensions.partialclone\n-bad\0")],
            Err(VcsError::Failed("not a usable promisor remote: -bad".into()))),
        ("config exit", vec![list(), missing(), exit(128, "not a git repository")], Err(VcsError::NotAWorkingCopy)),
        ("fetch", fetch(stdout(b"")), Ok(())),
        ("fetch exit", fetch(exit(128, "not a git repository")), Err(VcsError::NotAWorkingCopy)),
        ("fetch refused", fetch(exit(128, "fatal: 'origin' does not appear to be a git repository")),
            Err(VcsError::Failed(VcsFailure::new("fatal: 'origin' does not appear to be a git repository", Some(128))))),
    ] {
        let count = steps.len();
        let run = ScriptedGitRun::new(steps);
        let answer = crate::prefetch_missing_blobs(&run, GitEnvPolicy::Lifecycle, Path::new("repo"),
            &Revision(TREE.into()), &["x".into(), "y".into()], &[("GIT_LITERAL_PATHSPECS", Some("1"))]);
        assert_eq!(answer, expected, "{row}");
        let asked = run.asked();
        assert_eq!(asked.len(), count, "{row}");
        let env = &[("GIT_LITERAL_PATHSPECS", "1"), ("GIT_NO_LAZY_FETCH", "1")];
        request(row, &asked[0], &["-c", "diff.autoRefreshIndex=false", "ls-tree", "-r", "-z", TREE, "--", "x", "y"], env, None);
        if count == 1 { continue; }
        request(row, &asked[1], &["-c", "diff.autoRefreshIndex=false", "cat-file", "--batch-check"], env,
            Some(b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\nbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\n"));
        if count == 2 { continue; }
        request(row, &asked[2], &["-c", "diff.autoRefreshIndex=false", "config", "-z", "--get-regexp",
            r"^(extensions\.partialclone|remote\..+\.promisor)$"], &env[..1], None);
        if count == 3 { continue; }
        lock(row, &asked[3..], true);
        request(row, &asked[5], &["-c", "fetch.negotiationAlgorithm=noop", "fetch", "--no-tags", "--no-write-fetch-head",
            "--recurse-submodules=no", "--filter=blob:none", "--stdin", "--end-of-options", "origin"],
            &env[..1], Some(b"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\n"));
    }
}
