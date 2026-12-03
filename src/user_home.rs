//! `user_home`: the folder a leading `~` stands for, chosen from the environment's home variables.

use std::ffi::OsString;
use std::path::PathBuf;

/// `home` (the value of `HOME`) whenever it is set, even when empty; else, on Windows only, `userprofile` (the value
/// of `USERPROFILE`), since Windows sets no `HOME` of its own; else None, and a leading `~` stays as written.
/// Elsewhere `userprofile` is ignored.
pub(crate) fn user_home(home: Option<OsString>, userprofile: Option<OsString>) -> Option<PathBuf> {
    home.or(if cfg!(windows) { userprofile } else { None }).map(PathBuf::from)
}
