//! `with_lock_suffix`: a file's path with `.lock` added, as git names the file's lock.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// `path` with `.lock` added to its file name, as git names a file's lock.
pub(crate) fn with_lock_suffix(path: &Path) -> PathBuf {
    let mut name = OsString::from(path.as_os_str());
    name.push(".lock");
    PathBuf::from(name)
}
