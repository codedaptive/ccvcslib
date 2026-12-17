// codechi:test zut
use crate::{GitVcs, Vcs, VcsError};
use std::path::Path;

#[test]
fn ref_value_refuses_a_name_that_is_not_a_full_ref_before_git_runs() {
    for name in ["main", "heads/main", "-refs/heads/main", "--all", "", "HEAD"] {
        assert_eq!(
            GitVcs::default().ref_value(Path::new("/nonexistent"), name),
            Err(VcsError::Failed("not a full ref name".into())),
            "{name:?}"
        );
    }
}
