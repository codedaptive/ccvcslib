// codechi:test zut
use crate::changes::git_check_tree_tests::*;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_run_api::{GitAsked, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn working_copy_run_fill() {
    for (row, fails) in [("read", Some(0)), ("checkout", Some(1)), ("filled", None)] {
        let mut script = vec![GitScripted::LockPaths(Ok(vec!["held".into()]))];
        for i in 0..=fails.unwrap_or(1) {
            script.push(GitScripted::LocksLeft(vec![]));
            script.push(if fails == Some(i) { exit(128, "not a git repository") } else { stdout(b"") });
        }
        let run = ScriptedGitRun::new(script);
        let answer = crate::git_fill_working_copy(&run, GitEnvPolicy::Lifecycle, Path::new("repo"));
        assert_eq!(answer, if fails.is_some() { Err(VcsError::NotAWorkingCopy) } else { Ok(()) }, "{row}");
        let asked = run.asked();
        lock(row, &asked, false);
        request(row, &asked[2], &["read-tree", "--reset", "--no-sparse-checkout", "HEAD"], STORED, None);
        if fails != Some(0) {
            assert!(matches!(&asked[3], GitAsked::LocksLeftAfter(p) if p == &[Path::new("held")]), "{row}");
            request(row, &asked[4], &["checkout-index", "-a", "-f", "-u", "--ignore-skip-worktree-bits"], STORED, None);
        }
    }
}
