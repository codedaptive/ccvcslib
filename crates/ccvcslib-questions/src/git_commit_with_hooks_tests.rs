// codechi:test zut
//! Unit test that `git_commit_with_hooks` refuses before any git process starts; each refusal is covered by
//! commit_tree_refusals_tests.rs.

use super::git_commit_with_hooks::git_commit_with_hooks;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

#[test]
fn git_commit_with_hooks_refuses_before_any_run() {
    // A folder that does not exist: a git run there would answer NotAWorkingCopy, not this.
    let dir = Path::new("/nonexistent/ccvcslib");
    let answer = git_commit_with_hooks(GitEnvPolicy::Lifecycle, dir, &Revision("abc".into()), &[], "m", None, None);
    let Err(VcsError::Failed(failure)) = &answer else { panic!("{answer:?}") };
    assert_eq!(failure.exit_status, None, "{answer:?}");
    assert_eq!(failure.message, "not a revision id");
}
