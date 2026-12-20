//! `sparse_query_path`: the path question 84 is asked about, checked, and whether it names a folder.

use ccvcslib_data::VcsError;
use super::check_usable_path::check_usable_path;

/// `path` with one trailing `/` dropped, and true when it had one (asked as a folder), false otherwise (asked as a
/// file). What is left must pass question 80's check, `check_usable_path` (not empty, no NUL, no leading or trailing
/// `/`, no empty, `.` or `..` part); otherwise Failed("not a usable path: ...") naming `path` as given. So `a/` is
/// ("a", true) and `a//`, `/` and `` are Failed.
pub fn sparse_query_path(path: &str) -> Result<(&str, bool), VcsError> {
    let (rest, is_folder) = path.strip_suffix('/').map_or((path, false), |rest| (rest, true));
    check_usable_path(rest, path)?;
    Ok((rest, is_folder))
}
