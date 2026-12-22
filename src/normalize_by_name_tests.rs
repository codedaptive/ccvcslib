// codechi:test zut
use crate::normalize_by_name::normalize_by_name;
use std::path::{Path, PathBuf};

#[test]
fn normalize_by_name_removes_dot_and_dot_dot_parts_by_name() {
    let rows = [
        ("/a/./b/../c", "/a/c"),
        ("/..", "/"),
        ("/a/../../b", "/b"),
        ("../a", "../a"),
        ("a/../../b", "../b"),
        ("a/b/..", "a"),
        ("a/..", ""),
        ("./a/./b", "a/b"),
        ("../../a", "../../a"),
        ("/r/wt/../repo/.git/worktrees/wt", "/r/repo/.git/worktrees/wt"),
    ];
    for (path, expected) in rows {
        assert_eq!(normalize_by_name(Path::new(path)), PathBuf::from(expected), "{path}");
    }
}
