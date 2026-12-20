// codechi:test zut
//! Unit tests of `refuse_tree_paths`: each refusal, its order, and paths it lets through.

use super::refuse_tree_paths::refuse_tree_paths;
use ccvcslib_data::TreeWithPathsRefusal::{self, NotAsStored, Overlap, Unusable};

#[test]
fn refuse_tree_paths_answers_first_refusal_in_path_order() {
    let unusable = |path: &str| Some(Unusable { path: path.into() });
    let not_stored = |path: &str| Some(NotAsStored { path: path.into() });
    let overlap = |folder: &str, inner: &str| Some(Overlap { folder: folder.into(), inner: inner.into() });
    let rows: [(&[&str], Option<TreeWithPathsRefusal>); 18] = [
        (&[""], unusable("")),
        (&["a\0b"], unusable("a\0b")),
        (&["-x"], None),
        (&["/a"], not_stored("/a")),
        (&["a/"], not_stored("a/")),
        (&["a//b"], not_stored("a//b")),
        (&["./a"], not_stored("./a")),
        (&["a/.."], not_stored("a/..")),
        (&["ok", "-x", "/a"], not_stored("/a")),
        (&["/a", "-x"], not_stored("/a")),
        (&["a", "a/b", "/c"], not_stored("/c")),
        (&["a", "a/b"], overlap("a", "a/b")),
        (&["a/b", "a"], overlap("a", "a/b")),
        (&["x/y", "p", "x", "p/q"], overlap("x", "x/y")),
        (&["p", "x/y", "p/q", "x"], overlap("p", "p/q")),
        (&["a:b", "a*", "dir/file", "a", "ab", "a.b", ".hidden"], None),
        (&["a", "a"], None),
        (&[], None),
    ];
    for (paths, expected) in rows {
        let paths = paths.iter().map(|path| path.to_string()).collect::<Vec<_>>();
        assert_eq!(refuse_tree_paths(&paths), expected, "{paths:?}");
    }
}
