// codechi:test zut
use crate::{GitVcs, Vcs};
use std::path::Path;

#[test]
fn is_valid_ref_name_is_false_without_git_for_a_name_outside_refs_or_holding_nul() {
    for name in ["heads/main", "main", "-refs/heads/x", "--normalize", "", "refs/heads/a\0b"] {
        assert_eq!(GitVcs::default().is_valid_ref_name(Path::new("/nonexistent"), name), Ok(false), "{name:?}");
    }
}
