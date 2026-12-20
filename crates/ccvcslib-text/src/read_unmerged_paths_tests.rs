// codechi:test zut
//! Unit tests of `read_unmerged_paths` over `ls-files --unmerged -z` output written out by hand.

use super::read_unmerged_paths::read_unmerged_paths;
use ccvcslib_data::VcsError;

#[test]
fn read_unmerged_paths_names_each_path_once_in_order() {
    let base = "100644 df967b96a579e45a18b8251732d16804b2e56a55 1\tsrc/deep/conflict\0";
    let ours = "100644 5a4d4c8bc3ebd3e5b4a2c9a7f0e86a7b7a63c8a5 2\tsrc/deep/conflict\0";
    let theirs = "100644 0f6d4b9f5c1a0a0f1e4cb3e2c5ad6e1d2b3c4d5e 3\tsrc/deep/conflict\0";
    let other = "100644 0f6d4b9f5c1a0a0f1e4cb3e2c5ad6e1d2b3c4d5e 2\ta b\0";
    let three = format!("{base}{ours}{theirs}");
    let two = format!("{base}{ours}{other}{theirs}");
    for (stdout, expected) in [
        (three.as_bytes(), vec!["src/deep/conflict"]),
        (two.as_bytes(), vec!["src/deep/conflict", "a b"]),
        (b"".as_slice(), vec![]),
    ] {
        assert_eq!(read_unmerged_paths(stdout), Ok(expected.into_iter().map(String::from).collect()), "{stdout:?}");
    }
    for stdout in [b"100644 df96 1 no-tab\0".as_slice(), b"100644 df96 1\t\xff\0".as_slice()] {
        assert!(matches!(read_unmerged_paths(stdout), Err(VcsError::Failed(_))), "{stdout:?}");
    }
}
