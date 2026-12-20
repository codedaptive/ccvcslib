// codechi:test zut
use super::git_remove_working_copy::git_remove_working_copy;
use ccvcslib_data::{GitEnvPolicy, VcsError, VcsFailure};
use std::path::Path;

#[test]
fn git_remove_working_copy_refuses_before_any_run() {
    // A folder that does not exist: a git run there is NotAWorkingCopy, never Failed with no exit status.
    let dir = Path::new("/nonexistent/ccvcslib-remove-working-copy");
    for even_with_changes in [false, true] {
        let answer = git_remove_working_copy(GitEnvPolicy::Lifecycle, dir, Path::new(""), even_with_changes);
        assert!(
            matches!(answer, Err(VcsError::Failed(VcsFailure { exit_status: None, .. }))),
            "{even_with_changes}: {answer:?}"
        );
    }
}
