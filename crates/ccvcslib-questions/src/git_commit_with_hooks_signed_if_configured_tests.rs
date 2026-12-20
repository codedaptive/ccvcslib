// codechi:test zut
//! Unit test that `git_commit_with_hooks_signed_if_configured` refuses before any git runs, its configuration read
//! included; each refusal is covered by commit_tree_refusals_tests.rs.

use super::git_commit_with_hooks_signed_if_configured::git_commit_with_hooks_signed_if_configured;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

#[test]
fn git_commit_with_hooks_signed_if_configured_refuses_before_any_run() {
    // A folder that does not exist: the configuration read there would answer NotAWorkingCopy, not this.
    let dir = Path::new("/nonexistent/ccvcslib-commit-with-hooks-signed");
    let tree = Revision("abc".into());
    let answer = git_commit_with_hooks_signed_if_configured(GitEnvPolicy::Lifecycle, dir, &tree, &[], "m", None, None);
    let Err(VcsError::Failed(failure)) = &answer else { panic!("{answer:?}") };
    assert_eq!(failure.exit_status, None, "{answer:?}");
    assert_eq!(failure.message, "not a revision id");
}
