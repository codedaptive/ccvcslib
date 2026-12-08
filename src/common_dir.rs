//! `common_dir`: the common dir a git dir's `commondir` file names.

use super::first_line::first_line;
use super::normalize_by_name::normalize_by_name;
use std::path::{Path, PathBuf};

/// The common dir that `commondir_bytes`, the contents of `<git_dir>/commondir`, names: its `first_line` joined to
/// `git_dir` (an absolute line replaces it, as `Path::join` does), then `normalize_by_name`. None when `first_line`
/// is None. The caller reads the file.
pub(crate) fn common_dir(git_dir: &Path, commondir_bytes: &[u8]) -> Option<PathBuf> {
    first_line(commondir_bytes).map(|line| normalize_by_name(&git_dir.join(line)))
}
