// codechi:test zut
use crate::{GitVcs, Vcs, VcsError};
use std::path::Path;

#[test]
fn remote_push_urls_refuses_an_unusable_remote_before_git_runs() {
    assert_eq!(
        GitVcs::default().remote_push_urls(Path::new("/nonexistent"), "-oops"),
        Err(VcsError::Failed("not a usable remote name".into()))
    );
}
