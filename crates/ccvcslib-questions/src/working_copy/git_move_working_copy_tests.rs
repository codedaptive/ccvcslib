// codechi:test zut
use crate::changes::git_check_tree_tests::*;
use ccvcslib_data::{GitEnvPolicy, MoveOutcome, Revision, VcsError};
use ccvcslib_run_api::{GitAsked, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn working_copy_run_move() {
    let to = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    let blocked = || MoveOutcome::Refused { paths: vec!["a".into(), "b".into(), "c".into()] };
    for (row, from, target, expected) in [
        ("from", "abcd", to, Err(VcsError::Failed("not a revision id".into()))),
        ("to", TREE, "bad", Err(VcsError::Failed("not a revision id".into()))),
        ("refresh", TREE, to, Err(VcsError::NotAWorkingCopy)),
        ("dry", TREE, to, Ok(blocked())),
        ("write", TREE, to, Ok(blocked())),
        ("other", TREE, to, Err(VcsError::NotAWorkingCopy)),
        ("move", TREE, to, Ok(MoveOutcome::Moved)),
    ] {
        let mut steps = vec![];
        if from == TREE { steps.push(stdout(b"tree")); }
        if from == TREE && target == to {
            steps.extend([stdout(b"tree"), GitScripted::LockPaths(Ok(vec!["held".into()]))]);
            for phase in ["refresh", "dry", "write"] {
                steps.push(GitScripted::LocksLeft(vec![]));
                if row == phase || (row == "other" && phase == "dry") {
                    steps.extend(refusal(row));
                    break;
                }
                steps.push(stdout(b""));
            }
        }
        let run = ScriptedGitRun::new(steps);
        let answer = crate::git_move_working_copy(&run, GitEnvPolicy::Lifecycle, Path::new("repo"),
            &Revision(from.into()), &Revision(target.into()));
        assert_eq!(answer, expected, "{row}");
        let asked = run.asked();
        if from != TREE {
            assert!(asked.is_empty(), "{row}");
            continue;
        }
        request(row, &asked[0], &["-c", "diff.autoRefreshIndex=false", "cat-file", "-t", "--end-of-options", TREE], STORED, None);
        if target != to { continue; }
        request(row, &asked[1], &["-c", "diff.autoRefreshIndex=false", "cat-file", "-t", "--end-of-options", to], STORED, None);
        lock(row, &asked[2..], false);
        request(row, &asked[4], &["update-index", "-q", "--unmerged", "--refresh"], STORED, None);
        if row == "refresh" { continue; }
        assert!(matches!(&asked[5], GitAsked::LocksLeftAfter(p) if p.is_empty()), "{row}");
        request(row, &asked[6], &["read-tree", "--no-sparse-checkout", "-n", "-m", "-u", "--end-of-options", TREE, to], STORED, None);
        if matches!(row, "write" | "move") {
            assert!(matches!(&asked[7], GitAsked::LocksLeftAfter(p) if p == &[Path::new("held")]), "{row}");
            request(row, &asked[8], &["read-tree", "-m", "-u", "--end-of-options", TREE, to], STORED, None);
        }
    }
}

fn refusal(row: &str) -> Vec<GitScripted> {
    if matches!(row, "refresh" | "other") { return vec![exit(128, "not a git repository")]; }
    vec![exit(128, "error: Entry 'a' not uptodate. Cannot merge."), stdout(b"b\0c\0"), stdout(b"b\0"), stdout(b"? c\0")]
}
