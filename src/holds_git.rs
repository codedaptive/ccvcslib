//! `holds_git`: whether a folder is another repository, for a folder walk not to enter it.
//!
//! No sibling unit tests: it reads the filesystem, which a unit test may not; it is proved by
//! tests/vcs/git_vcs_folder_ignored_files.rs and tests/vcs/git_vcs_folder_ignored_folders.rs.

use std::fs;
use std::path::Path;

/// Whether `folder` holds a `.git` entry of any kind, which makes it another repository.
pub(crate) fn holds_git(folder: &Path) -> bool {
    fs::symlink_metadata(folder.join(".git")).is_ok()
}
