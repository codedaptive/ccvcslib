// codechi:test zut
use super::child_names::child_names;
use super::test_tree::tree;
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::path::Path;

#[test]
fn child_names_are_the_next_plain_name_of_each_entry_below_the_parent() {
    let tree = tree();
    let rows: &[(&str, &[&str])] = &[
        ("", &["rel"]),
        ("/root/nest", &["beside", "inner"]),
        ("/root/folder", &["a"]),
        ("/root/folder/a", &[]),
        ("/root/gone", &[]),
    ];
    for &(parent, expected) in rows {
        let names = child_names(&tree, Path::new(parent)).collect::<BTreeSet<_>>();
        let expected = expected.iter().map(OsStr::new).collect::<BTreeSet<_>>();
        assert_eq!(names, expected, "{parent:?}");
    }
}
