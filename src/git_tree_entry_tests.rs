use crate::{GitVcs, Revision, Vcs, VcsError};
use std::path::Path;

#[test]
fn git_tree_entry_refuses_before_git_runs() {
    let full = Revision("a".repeat(40));
    for (label, tree, path, message) in [
        ("short id", Revision("abcd".into()), "file", "not a revision id"),
        ("name", Revision("HEAD".into()), "file", "not a revision id"),
        ("option id", Revision("--all".into()), "file", "not a revision id"),
        ("empty path", full.clone(), "", "not a usable tree path: \"\""),
        ("option path", full.clone(), "-x", "not a usable tree path: \"-x\""),
        ("folder path", full.clone(), "a/", "not a usable tree path: \"a/\""),
        ("nul path", full.clone(), "a\0b", "not a usable tree path: \"a\\0b\""),
    ] {
        assert_eq!(
            GitVcs::default().tree_entry(Path::new("/nonexistent"), &tree, path),
            Err(VcsError::Failed(message.into())),
            "{label}"
        );
    }
}
