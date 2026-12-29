// codechi:test zut
use super::implicit_folder::implicit_folder;
use super::test_tree::tree;
use std::path::Path;

#[test]
fn implicit_folder_is_a_path_with_no_entry_of_its_own_above_one() {
    let tree = tree();
    let rows = [
        ("", true),
        ("/root", true),
        ("/root/nest", true),
        ("/root/folder", false),
        ("/root/folder/a", false),
        ("/root/gone", false),
    ];
    for (path, expected) in rows {
        assert_eq!(implicit_folder(&tree, Path::new(path)), expected, "{path:?}");
    }
}
