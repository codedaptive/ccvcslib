// codechi:test zut
use crate::{GitVcs, Revision, Vcs, VcsError};
use std::path::Path;

#[test]
fn is_ancestor_refuses_a_revision_that_is_not_a_full_id_before_git_runs() {
    let full = "a".repeat(40);
    for (label, a, b) in [
        ("abbreviated first", "abcd".to_string(), full.clone()),
        ("option first", "--all".to_string(), full.clone()),
        ("41-digit first", "a".repeat(41), full.clone()),
        ("abbreviated second", full.clone(), "abcd".to_string()),
        ("name second", full.clone(), "HEAD".to_string()),
        ("expression second", full.clone(), format!("{}~", "a".repeat(39))),
        ("empty second", full.clone(), String::new()),
    ] {
        assert_eq!(
            GitVcs::default().is_ancestor(Path::new("/nonexistent"), &Revision(a), &Revision(b)),
            Err(VcsError::Failed("not a revision id".into())),
            "{label}"
        );
    }
}
