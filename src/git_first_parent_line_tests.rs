// codechi:test zut
use crate::{GitVcs, Revision, Vcs, VcsError};
use std::path::Path;

#[test]
fn first_parent_line_refuses_a_revision_that_is_not_a_full_id_before_git_runs() {
    let full = "a".repeat(64);
    for (label, base, tip) in [
        ("abbreviated base", "abcd".to_string(), full.clone()),
        ("option base", "--exclude-first-parent-only".to_string(), full.clone()),
        ("39-digit base", "a".repeat(39), full.clone()),
        ("abbreviated tip", full.clone(), "abcd".to_string()),
        ("name tip", full.clone(), "HEAD".to_string()),
        ("65-digit tip", full.clone(), "a".repeat(65)),
        ("empty tip", full.clone(), String::new()),
    ] {
        assert_eq!(
            GitVcs::default().first_parent_line(Path::new("/nonexistent"), &Revision(base), &Revision(tip)),
            Err(VcsError::Failed("not a revision id".into())),
            "{label}"
        );
    }
}
