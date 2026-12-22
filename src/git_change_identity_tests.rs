// codechi:test zut
use crate::{GitVcs, Revision, Vcs, VcsError};
use std::path::Path;

#[test]
fn change_identity_refuses_a_commit_that_is_not_a_full_id_before_git_runs() {
    for (label, commit) in [
        ("abbreviated", "abcd".to_string()),
        ("name", "HEAD".to_string()),
        ("option", "--output=x".to_string()),
        ("41 digits", "a".repeat(41)),
        ("39 digits", "a".repeat(39)),
        ("not hex", "g".repeat(40)),
        ("empty", String::new()),
    ] {
        assert_eq!(
            GitVcs::default().change_identity(Path::new("/nonexistent"), &Revision(commit)),
            Err(VcsError::Failed("not a revision id".into())),
            "{label}"
        );
    }
}
