// codechi:test zut
use crate::not_a_folder::not_a_folder;
use std::io::{Error, ErrorKind};

#[test]
fn only_a_missing_path_or_one_that_is_not_a_folder_is_not_a_folder() {
    let rows: [(&str, std::io::Result<bool>, bool); 5] = [
        ("a folder", Ok(true), false),
        ("a file", Ok(false), true),
        ("a missing path", Err(Error::from(ErrorKind::NotFound)), true),
        ("a path through a file", Err(Error::from(ErrorKind::NotADirectory)), true),
        ("a path git may not read", Err(Error::from(ErrorKind::PermissionDenied)), false),
    ];
    for (case, found, expected) in rows {
        assert_eq!(not_a_folder(found), expected, "{case}");
    }
}
