//! `check_cone_paths`: the refusal of folder paths a partial working copy cannot be given.

use ccvcslib_data::VcsError;

/// Ok when every path is usable; else Failed naming the first that is empty, holds a line break (`\n` or `\r`) or
/// NUL, or starts with `-`, which the question answers before git runs. A line break would split git's list of
/// cone folders; a leading `-` would reach git as an option.
pub fn check_cone_paths(paths: &[String]) -> Result<(), VcsError> {
    match paths.iter().find(|path| path.is_empty() || path.starts_with('-') || path.contains(['\n', '\r', '\0'])) {
        Some(path) => Err(VcsError::Failed(format!("not a usable path: {path:?}").into())),
        None => Ok(()),
    }
}
