// codechi:test zut
use crate::{GitVcs, Vcs, VcsError};
use std::path::Path;

#[test]
fn refs_under_refuses_a_non_empty_prefix_that_is_not_under_refs_before_git_runs() {
    for prefix in ["heads/", "-refs/", "--count=1", "HEAD"] {
        assert_eq!(
            GitVcs::default().refs_under(Path::new("/nonexistent"), prefix),
            Err(VcsError::Failed("not a full ref name".into())),
            "{prefix:?}"
        );
    }
}
