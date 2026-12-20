// codechi:test zut
use crate::changes::git_check_tree_tests::*;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use ccvcslib_run_api::{GitFilesAsked, GitScripted, ScriptedGitFiles, ScriptedGitRun, ScriptedPath};
use std::path::Path;

#[test]
fn working_copy_run_git_set_index() {
    for (row, id, script, expected) in [
        ("short", "abc123", vec![], VcsError::Failed("not a revision id".into())),
        ("empty", "", vec![], VcsError::Failed("not a revision id".into())),
        ("blob", TREE, vec![stdout(b"blob")], VcsError::Failed("not a tree id".into())),
        ("reset", TREE, vec![stdout(b"tree"), exit(128, "not a git repository")], VcsError::NotAWorkingCopy),
    ] {
        let mut steps = vec![];
        if id == TREE {
            steps.extend([GitScripted::LockPaths(Ok(vec!["held".into()])), GitScripted::LocksLeft(vec![])]);
        }
        steps.extend(script);
        let run = ScriptedGitRun::new(steps);
        let files = ScriptedGitFiles::new(vec![], None);
        let answer = crate::git_set_index(&run, &files, GitEnvPolicy::Lifecycle, Path::new("repo"), &Revision(id.into()));
        assert_eq!(answer, Err(expected), "{row}");
        assert!(files.asked().is_empty(), "{row}");
        let asked = run.asked();
        if id != TREE {
            assert!(asked.is_empty(), "{row}");
            continue;
        }
        lock(row, &asked, false);
        let asked = &asked[2..];
        request(row, &asked[0], &["-c", "diff.autoRefreshIndex=false", "cat-file", "-t", "--end-of-options", TREE], STORED, None);
        if row == "reset" {
            request(row, &asked[1], &["read-tree", "--reset", "--end-of-options", TREE],
                STORED, None);
        }
    }
}

#[test]
fn set_index_stops_at_unset_sparse_config_or_present_outside_file() {
    for (row, setting, partial) in [("unset", exit(1, ""), false), ("partial", stdout(b"true"), true)] {
        let mut steps = vec![
            GitScripted::LockPaths(Ok(vec!["held".into()])), GitScripted::LocksLeft(vec![]),
            stdout(b"tree"), stdout(b""), setting,
        ];
        if partial {
            steps.extend([stdout(b"\n"), stdout(b"present\0"), stdout(b"")]);
        }
        let run = ScriptedGitRun::new(steps);
        let files = ScriptedGitFiles::new(vec![("repo/present".into(), ScriptedPath::File(vec![]))], None);
        let answer = crate::git_set_index(&run, &files, GitEnvPolicy::Lifecycle, Path::new("repo"), &Revision(TREE.into()));
        assert_eq!(answer, Ok(()), "{row}");
        let asked = run.asked();
        lock(row, &asked, false);
        assert_eq!(asked.len(), if partial { 8 } else { 5 }, "{row}");
        let prefix = &["-c", "diff.autoRefreshIndex=false"][..];
        request(row, &asked[2], &[prefix, &["cat-file", "-t", "--end-of-options", TREE]].concat(), STORED, None);
        request(row, &asked[3], &["read-tree", "--reset", "--end-of-options", TREE], STORED, None);
        request(row, &asked[4], &[prefix, &["config", "--type=bool", "--get", "core.sparseCheckout"]].concat(), STORED, None);
        if !partial {
            assert!(files.asked().is_empty(), "{row}");
            continue;
        }
        request(row, &asked[5], &[prefix, &["rev-parse", "--show-cdup"]].concat(), STORED, None);
        request(row, &asked[6], &[prefix, &["ls-files", "-z"]].concat(), STORED, None);
        request(row, &asked[7], &[prefix, &["sparse-checkout", "check-rules", "-z"]].concat(), STORED, Some(b"present\0"));
        assert_eq!(files.asked(), [GitFilesAsked::Kind("repo/present".into(), false)], "{row}");
    }
}
