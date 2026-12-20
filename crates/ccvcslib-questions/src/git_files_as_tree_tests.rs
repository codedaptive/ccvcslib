// codechi:test zut
//! Unit tests of `git_files_as_tree`'s refusals, which answer before git runs.

use super::git_files_as_tree::git_files_as_tree;
use ccvcslib_data::{Exclude, GitEnvPolicy, Revision, VcsError};
use std::path::Path;

#[test]
fn git_files_as_tree_refuses_before_any_run() {
    // A folder that does not exist: a git run there would answer NotAWorkingCopy, not these.
    let dir = Path::new("/nonexistent/ccvcslib");
    let id = Revision("1".repeat(40));
    let short = Revision("abc1234".into());
    let cases: [(&Revision, Vec<Exclude>, &str); 2] = [
        (&short, vec![], "not a revision id"),
        (&id, vec![Exclude::Folder("..".into())], "not a usable exclude: \"..\""),
    ];
    for (base, excludes, expected) in cases {
        let answer = git_files_as_tree(GitEnvPolicy::Lifecycle, dir, base, excludes.as_slice());
        let Err(VcsError::Failed(failure)) = &answer else { panic!("{base:?} {excludes:?}: {answer:?}") };
        assert_eq!(failure.exit_status, None, "{answer:?}");
        assert_eq!(failure.message, expected);
    }
}
