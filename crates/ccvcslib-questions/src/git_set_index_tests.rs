// codechi:test zut
use super::git_set_index::git_set_index;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

#[test]
fn git_set_index_refuses_before_any_run() {
    // A folder that does not exist: a git run there would answer something other than these.
    let dir = Path::new("/nonexistent/ccvcslib-set-index");
    for (tree, message) in [("abc123", "not a revision id"), ("", "not a revision id")] {
        assert_eq!(
            git_set_index(GitEnvPolicy::Lifecycle, dir, &Revision(tree.into())),
            Err(VcsError::Failed(message.into())),
            "{tree:?}"
        );
    }
}
