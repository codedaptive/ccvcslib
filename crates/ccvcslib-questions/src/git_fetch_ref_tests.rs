// codechi:test zut
use super::git_fetch_ref::git_fetch_ref;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use std::path::Path;

#[test]
fn git_fetch_ref_answers_before_any_run() {
    // A folder that does not exist: a git run there would answer something other than these.
    let dir = Path::new("/nonexistent/ccvcslib-fetch-ref");
    assert_eq!(
        git_fetch_ref(GitEnvPolicy::Lifecycle, dir, "-o", "refs/heads/a", "refs/heads/b"),
        Err(VcsError::Failed("not a usable remote name".into()))
    );
}
