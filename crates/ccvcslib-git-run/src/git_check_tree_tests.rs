// codechi:test zut
use super::git_check_tree::git_check_tree;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

#[test]
fn git_check_tree_refuses_a_short_id_before_any_run() {
    // A folder that does not exist: a git run there would answer something other than this.
    let dir = Path::new("/nonexistent/ccvcslib-check-tree");
    assert_eq!(
        git_check_tree(GitEnvPolicy::Lifecycle, dir, &Revision("abc123".into())),
        Err(VcsError::Failed("not a revision id".into()))
    );
}
