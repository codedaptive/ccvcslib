// codechi:test zut
use super::git_move_working_copy::git_move_working_copy;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

#[test]
fn git_move_working_copy_refuses_before_any_run() {
    // A folder that does not exist: a git run there would answer something other than this. Only `from` is refused
    // before any run: `to` is checked after `from`'s tree check has run git.
    let dir = Path::new("/nonexistent/ccvcslib-move-working-copy");
    assert_eq!(
        git_move_working_copy(GitEnvPolicy::Lifecycle, dir, &Revision("abcd".into()), &Revision("a".repeat(40))),
        Err(VcsError::Failed("not a revision id".into()))
    );
}
