// codechi:test zut
use crate::changes::git_check_tree_tests::*;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use ccvcslib_run_api::ScriptedGitRun;
use std::path::Path;

#[test]
fn working_copy_run_blockers() {
    for (row, script, expected) in [
        ("local", vec![stdout(b"z\0a\0x\0"), stdout(b"z\0"), stdout(b"C a\0R x\0C x\0")],
            Ok(vec!["a".into(), "named".into(), "z".into()])),
        ("named", vec![stdout(b""), stdout(b""), stdout(b"")], Ok(vec!["named".into()])),
        ("exit", vec![exit(128, "not a git repository")], Err(VcsError::NotAWorkingCopy)),
    ] {
        let run = ScriptedGitRun::new(script);
        let answer = crate::git_move_refusal_paths(&run, GitEnvPolicy::Lifecycle, Path::new("repo"),
            &Revision("old".into()), &Revision("new".into()), "named");
        assert_eq!(answer, expected, "{row}");
        let asked = run.asked();
        request(row, &asked[0], &["-c", "diff.autoRefreshIndex=false", "diff", "--name-only", "-z",
            "--no-renames", "--end-of-options", "old", "new", "--"], STORED, None);
        if row != "exit" {
            request(row, &asked[1], &["-c", "diff.autoRefreshIndex=false", "diff-index", "--cached",
                "--name-only", "-z", "--end-of-options", "old", "--"], STORED, None);
            request(row, &asked[2], &["-c", "diff.autoRefreshIndex=false", "ls-files", "-z", "-t", "-m",
                "-d", "-o", "--exclude-standard", "--full-name", "--", ":/"], STORED, None);
        }
    }
}
