// codechi:test zut
//! Unit test that `git_commit_tree` refuses before git runs; each refusal is covered by commit_tree_refusals_tests.rs.

use super::git_commit_tree::git_commit_tree;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

#[test]
fn git_commit_tree_refuses_before_any_run() {
    // A folder that does not exist: a git run there would answer NotAWorkingCopy, not this.
    let dir = Path::new("/nonexistent/ccvcslib-commit-tree");
    let answer = git_commit_tree(GitEnvPolicy::Lifecycle, dir, &Revision("abc".into()), &[], "m", None, None);
    let Err(VcsError::Failed(failure)) = &answer else { panic!("{answer:?}") };
    assert_eq!(failure.exit_status, None, "{answer:?}");
    assert_eq!(failure.message, "not a revision id");
}
