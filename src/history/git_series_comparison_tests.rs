// codechi:test zut
use crate::{GitVcs, Revision, SeriesRange, Vcs, VcsError};
use std::path::Path;

#[test]
fn series_comparison_refuses_an_id_that_is_not_a_full_id_before_git_runs() {
    let full = || Revision("a".repeat(40));
    let bad = |s: &str| Revision(s.to_string());
    let range = |base: Revision, tip: Revision| SeriesRange { base, tip };
    for (label, old, new) in [
        ("old base abbreviated", range(bad("abcd"), full()), range(full(), full())),
        ("old tip a name", range(full(), bad("HEAD")), range(full(), full())),
        ("new base an option", range(full(), full()), range(bad("--creation-factor=1"), full())),
        ("new tip empty", range(full(), full()), range(full(), bad(""))),
        ("old tip a range", range(full(), bad(&format!("{}..{}", "a".repeat(40), "b".repeat(40)))), range(full(), full())),
        ("new tip 41 digits", range(full(), full()), range(full(), Revision("a".repeat(41)))),
    ] {
        assert_eq!(
            GitVcs::default().series_comparison(Path::new("/nonexistent"), old, new),
            Err(VcsError::Failed("not a revision id".into())),
            "{label}"
        );
    }
}
