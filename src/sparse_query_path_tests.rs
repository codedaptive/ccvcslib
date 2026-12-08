use crate::sparse_query_path::sparse_query_path;
use crate::{VcsError, VcsFailure};

fn refused(message: &str) -> Result<(&'static str, bool), VcsError> {
    Err(VcsError::Failed(VcsFailure { message: message.to_string(), exit_status: None }))
}

#[test]
fn sparse_query_path_drops_one_trailing_slash_and_refuses_unusable_paths() {
    let rows = [
        ("a/", Ok(("a", true))),
        ("a", Ok(("a", false))),
        ("a/b", Ok(("a/b", false))),
        ("a/b/", Ok(("a/b", true))),
        ("a//", refused(r#"not a usable path: "a//""#)),
        ("/", refused(r#"not a usable path: "/""#)),
        ("", refused(r#"not a usable path: """#)),
        ("/a", refused(r#"not a usable path: "/a""#)),
        ("a/../b", refused(r#"not a usable path: "a/../b""#)),
        ("./a", refused(r#"not a usable path: "./a""#)),
        ("a\0b", refused(r#"not a usable path: "a\0b""#)),
    ];
    for (path, expected) in rows {
        assert_eq!(sparse_query_path(path), expected, "{path:?}");
    }
}
