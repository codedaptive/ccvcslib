// codechi:test zut
use crate::check_usable_path::check_usable_path;
use ccvcslib_data::{VcsError, VcsFailure};

fn refused(message: &str) -> Result<(), VcsError> {
    Err(VcsError::Failed(VcsFailure::new(message, None)))
}

#[test]
fn check_usable_path_takes_tree_paths_and_names_the_path_as_given() {
    let rows = [
        ("a plain path", "a/b", "a/b", Ok(())),
        ("empty", "", "", refused(r#"not a usable path: """#)),
        ("checked as a/, named as given", "a/", "a//", refused(r#"not a usable path: "a//""#)),
        ("a .. part", "../x", "../x", refused(r#"not a usable path: "../x""#)),
        ("a NUL", "a\0b", "a\0b", refused(r#"not a usable path: "a\0b""#)),
    ];
    for (label, path, as_given, expected) in rows {
        assert_eq!(check_usable_path(path, as_given), expected, "{label}");
    }
}
