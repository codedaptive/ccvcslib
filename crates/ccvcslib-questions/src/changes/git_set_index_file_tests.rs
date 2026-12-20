// codechi:test zut
use crate::changes::git_check_tree_tests::*;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use ccvcslib_run_api::ScriptedGitRun;
use std::path::Path;

#[test]
fn working_copy_run_git_set_index_file() {
    for (row, id, script, expected) in [
        ("short", "abc123", vec![], VcsError::Failed("not a revision id".into())),
        ("empty", "", vec![], VcsError::Failed("not a revision id".into())),
        ("blob", TREE, vec![stdout(b"blob")], VcsError::Failed("not a tree id".into())),
        ("reset", TREE, vec![stdout(b"tree"), exit(128, "not a git repository")], VcsError::NotAWorkingCopy),
    ] {
        let run = ScriptedGitRun::new(script);
        let answer = crate::git_set_index_file(&run, GitEnvPolicy::Lifecycle, Path::new("repo"),
            &Revision(id.into()), &[("GIT_INDEX_FILE", Some("private"))], &["-c", "core.hooksPath=off"]);
        assert_eq!(answer, Err(expected), "{row}");
        let asked = run.asked();
        if id != TREE {
            assert!(asked.is_empty(), "{row}");
            continue;
        }
        request(row, &asked[0], &["-c", "diff.autoRefreshIndex=false", "cat-file", "-t", "--end-of-options", TREE], STORED, None);
        if row == "reset" {
            request(row, &asked[1], &["-c", "core.hooksPath=off", "read-tree", "--reset", "--end-of-options", TREE],
                &[("GIT_INDEX_FILE", "private")], None);
        }
    }
}
