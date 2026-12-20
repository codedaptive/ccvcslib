// codechi:test zut
use crate::{GitVcs, Revision, Vcs, VcsError};
use std::path::Path;

#[test]
fn commits_between_refuses_a_revision_that_is_not_a_full_id_before_git_runs() {
    let full = "a".repeat(40);
    for (label, base, tip) in [
        ("abbreviated base", "abcd".to_string(), full.clone()),
        ("option base", "--all".to_string(), full.clone()),
        ("41-digit base", "a".repeat(41), full.clone()),
        ("abbreviated tip", full.clone(), "abcd".to_string()),
        ("name tip", full.clone(), "HEAD".to_string()),
        ("63-digit tip", full.clone(), "a".repeat(63)),
        ("empty tip", full.clone(), String::new()),
    ] {
        assert_eq!(
            GitVcs::default().commits_between(Path::new("/nonexistent"), &Revision(base), &Revision(tip)),
            Err(VcsError::Failed("not a revision id".into())),
            "{label}"
        );
    }
}
