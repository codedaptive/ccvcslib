// codechi:test zut
use crate::changes::git_check_tree_tests::*;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use ccvcslib_run_api::{GitAsked, GitFilesAsked, GitLimit, ScriptedGitFiles, ScriptedGitRun, ScriptedPath};
use std::path::Path;

#[test]
fn working_copy_run_git_set_index_file() {
    let row = "reset";
    let run = ScriptedGitRun::new(vec![stdout(b"tree"), exit(128, "not a git repository")]);
    let files = ScriptedGitFiles::new(vec![], None);
    let answer = crate::git_set_index_file(
        &run, &files, GitEnvPolicy::Lifecycle, Path::new("repo"), &Revision(TREE.into()),
        &[("GIT_INDEX_FILE", Some("private"))], &["-c", "core.hooksPath=off"],
    );
    assert_eq!(answer, Err(VcsError::NotAWorkingCopy));
    assert!(files.asked().is_empty());
    let asked = run.asked();
    request(row, &asked[0], &["-c", "diff.autoRefreshIndex=false", "cat-file", "-t", "--end-of-options", TREE], STORED, None);
    request(row, &asked[1], &["-c", "core.hooksPath=off", "read-tree", "--reset", "--end-of-options", TREE],
        &[("GIT_INDEX_FILE", "private")], None);
}

#[test]
fn private_index_marks_only_missing_outside_paths_from_the_top() {
    let row = "partial";
    let top = Path::new("repo/..");
    let files = ScriptedGitFiles::new(vec![
        ("repo".into(), ScriptedPath::Folder(vec![])), ("present".into(), ScriptedPath::File(vec![])),
    ], None);
    let entries = b"inside\0present\0missing\0";
    let run = ScriptedGitRun::new(vec![
        stdout(b"tree"), stdout(b""), stdout(b"true\n"), stdout(b"../\n"),
        stdout(entries), stdout(b"inside\0"), stdout(b""),
    ]);
    let answer = crate::git_set_index_file(
        &run, &files, GitEnvPolicy::Lifecycle, Path::new("repo"), &Revision(TREE.into()),
        &[("GIT_INDEX_FILE", Some("private"))], &["-c", "core.hooksPath=off"],
    );
    assert_eq!(answer, Ok(()));
    assert_eq!(files.asked(), [
        GitFilesAsked::Kind(top.join("present"), false), GitFilesAsked::Kind(top.join("missing"), false),
    ]);
    let asked = run.asked();
    assert_eq!(asked.len(), 7);
    let env = &[("GIT_INDEX_FILE", "private")];
    request(row, &asked[0], &["-c", "diff.autoRefreshIndex=false", "cat-file", "-t", "--end-of-options", TREE], STORED, None);
    request(row, &asked[1], &["-c", "core.hooksPath=off", "read-tree", "--reset", "--end-of-options", TREE], env, None);
    let prefix = &["-c", "core.hooksPath=off", "-c", "diff.autoRefreshIndex=false"][..];
    request(row, &asked[2], &[prefix, &["config", "--type=bool", "--get", "core.sparseCheckout"]].concat(), env, None);
    request(row, &asked[3], &[prefix, &["rev-parse", "--show-cdup"]].concat(), env, None);
    for (call, args, input) in [
        (&asked[4], &["ls-files", "-z"][..], None),
        (&asked[5], &["sparse-checkout", "check-rules", "-z"], Some(entries.as_slice())),
        (&asked[6], &["update-index", "-z", "--skip-worktree", "--stdin"], Some(b"missing\0")),
    ] {
        let GitAsked::Reply(r) = call else { panic!("{call:?}") };
        assert_eq!((&*r.cwd, r.policy, r.limit), (top, GitEnvPolicy::Lifecycle, GitLimit::Unlimited));
        assert_eq!(r.args, [prefix, args].concat());
        assert_eq!(r.env, [("GIT_INDEX_FILE".into(), Some("private".into()))]);
        assert_eq!(r.stdin.as_deref(), input);
        assert!(r.control.is_none());
    }
}
