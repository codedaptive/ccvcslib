//! `check_usable_path`: question 80's check of a path inside the working tree, shared by question 84.

use ccvcslib_data::VcsError;
use super::refuse_tree_paths::refuse_tree_paths;

/// Ok when `refuse_tree_paths` takes `path` (not empty, no NUL, no leading or trailing `/`, no empty, `.` or `..`
/// part); otherwise Failed("not a usable path: ...") naming `as_given`, the path as the caller was given it.
pub fn check_usable_path(path: &str, as_given: &str) -> Result<(), VcsError> {
    match refuse_tree_paths(&[path.to_string()]) {
        None => Ok(()),
        Some(_) => Err(VcsError::Failed(format!("not a usable path: {as_given:?}").into())),
    }
}
