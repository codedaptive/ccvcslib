// codechi:test zut
use crate::{GitVcs, Revision, Vcs, VcsError};
use std::path::Path;

#[test]
fn commit_details_refuses_a_commit_that_is_not_a_full_id_before_git_runs() {
    for (label, commit) in [
        ("abbreviated", "abcd".to_string()),
        ("39 digits", "a".repeat(39)),
        ("41 digits", "a".repeat(41)),
        ("65 digits", "a".repeat(65)),
        ("option", "--all".to_string()),
        ("name", "HEAD".to_string()),
        ("expression", format!("{}^", "a".repeat(39))),
        ("empty", String::new()),
    ] {
        assert_eq!(
            GitVcs::default().commit_details(Path::new("/nonexistent"), &Revision(commit)),
            Err(VcsError::Failed("not a revision id".into())),
            "{label}"
        );
    }
}
