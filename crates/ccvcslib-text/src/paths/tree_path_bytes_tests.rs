use super::tree_path_bytes;
use ccvcslib_data::VcsError::Failed;
#[cfg(unix)]
use std::os::unix::ffi::OsStrExt;
use std::{ffi::OsStr, path::Path};

#[test]
fn tree_path_bytes_keeps_literal_names_and_reports_unusable_paths() {
    for (name, path, expected) in [
        ("nested", OsStr::new("a/b"), Ok(b"a/b".as_slice())),
        ("leading dash", OsStr::new("-x"), Ok(b"-x".as_slice())),
        ("plain", OsStr::new("x"), Ok(b"x".as_slice())),
        ("leading dots", OsStr::new("..x"), Ok(b"..x".as_slice())),
        ("hidden", OsStr::new(".hidden"), Ok(b".hidden".as_slice())),
        ("embedded dots", OsStr::new("a..b"), Ok(b"a..b".as_slice())),
        ("parent", OsStr::new("../x"), Err(Failed("not a usable tree path: \"../x\"".into()))),
        ("current", OsStr::new("./x"), Err(Failed("not a usable tree path: \"./x\"".into()))),
        ("nested current", OsStr::new("a/./b"), Err(Failed("not a usable tree path: \"a/./b\"".into()))),
        ("nested parent", OsStr::new("a/../b"), Err(Failed("not a usable tree path: \"a/../b\"".into()))),
        ("trailing dot", OsStr::new("a/."), Err(Failed("not a usable tree path: \"a/.\"".into()))),
        ("dot", OsStr::new("."), Err(Failed("not a usable tree path: \".\"".into()))),
        ("double dot", OsStr::new(".."), Err(Failed("not a usable tree path: \"..\"".into()))),
        ("absolute", OsStr::new("/abs"), Ok(b"/abs".as_slice())),
        ("empty", OsStr::new(""), Err(Failed("not a usable tree path: \"\"".into()))),
        ("trailing slash", OsStr::new("a/"), Err(Failed("not a usable tree path: \"a/\"".into()))),
        ("NUL", OsStr::new("a\0b"), Err(Failed("not a usable tree path: \"a\\0b\"".into()))),
        #[cfg(unix)]
        ("non-UTF-8", OsStr::from_bytes(b"f\xff"), Ok(b"f\xff".as_slice())),
    ] {
        assert_eq!(tree_path_bytes(Path::new(path)), expected, "{name}");
    }
}
