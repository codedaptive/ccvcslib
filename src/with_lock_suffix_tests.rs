// codechi:test zut
use crate::with_lock_suffix::with_lock_suffix;
use std::path::{Path, PathBuf};

#[test]
fn unit_a_with_lock_suffix_adds_lock_to_the_file_name() {
    for (label, path, expected) in [
        ("absolute", "/a/b/index", "/a/b/index.lock"),
        ("relative", "b/index", "b/index.lock"),
        ("dotted name", "/a/config.worktree", "/a/config.worktree.lock"),
    ] {
        assert_eq!(with_lock_suffix(Path::new(path)), PathBuf::from(expected), "{label}");
    }
}
