// codechi:test zut
use super::resolve::resolve;
use super::test_tree::tree;
use std::io::ErrorKind::{self, NotADirectory, NotFound, PermissionDenied};
use std::path::{Path, PathBuf};

#[test]
fn resolve_walks_the_tree_as_the_disk_does() {
    let tree = tree();
    let rows: &[(&str, bool, Result<&str, ErrorKind>)] = &[
        ("/root/nest/inner/relative", true, Ok("/root/folder/a")),
        ("/root/nest/inner/relative", false, Ok("/root/nest/inner/relative")),
        ("/root/nest/beside/relative", true, Ok("/root/folder/a")),
        ("/root/absolute/a", false, Ok("/root/folder/a")),
        ("/root/chain", true, Ok("/root/folder/a")),
        ("/root/nest/inner/../inner/relative", false, Ok("/root/nest/inner/relative")),
        ("/root/gone", true, Ok("/root/gone")),
        ("/root/gone/a", true, Err(NotFound)),
        ("/root/gone/../folder", true, Err(NotFound)),
        ("/root/to_missing/a", true, Err(NotFound)),
        ("/root/folder/a/child", true, Err(NotADirectory)),
        ("/root/folder/a/..", true, Err(NotADirectory)),
        ("/root/refused/child", true, Err(NotADirectory)),
        ("/root/refused/..", true, Err(NotADirectory)),
        ("/root/other/child", true, Err(NotADirectory)),
        ("/root/other/..", true, Err(NotADirectory)),
        ("/root/denied", true, Ok("/root/denied")),
        ("/root/denied/child", true, Err(PermissionDenied)),
        ("/root/denied/../folder", true, Err(PermissionDenied)),
        ("../up/folder/a", true, Ok("../up/folder/a")),
        ("../../x", true, Ok("../../x")),
        ("rel/../../up/folder/a", true, Ok("../up/folder/a")),
        ("rel/link/a", true, Ok("../up/folder/a")),
        ("/../root/folder", true, Ok("/root/folder")),
        ("/root/folder/", false, Ok("/root/folder")),
        ("/root/folder/a/", false, Err(NotADirectory)),
        ("/root/refused/", false, Err(NotADirectory)),
        ("/root/other/", false, Err(NotADirectory)),
        ("/root/absolute/", false, Ok("/root/folder")),
        ("/root/absolute/.", false, Ok("/root/folder")),
        ("/root/to_file/", false, Err(NotADirectory)),
        ("/root/chain/", false, Err(NotADirectory)),
        ("/root/to_slash", true, Err(NotADirectory)),
        ("/root/to_slash", false, Ok("/root/to_slash")),
        ("/hop/1", true, Ok("/hop/41")),
        ("/hop/0", true, Err(ErrorKind::Other)),
    ];
    for &(path, follow_last, expected) in rows {
        let resolved = resolve(&tree, Path::new(path), follow_last).map_err(|error| error.kind());
        assert_eq!(resolved, expected.map(PathBuf::from), "{path} follow_last={follow_last}");
    }
}
