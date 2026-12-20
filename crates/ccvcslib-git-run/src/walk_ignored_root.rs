//! `walk_ignored_root`: the start of a walk for the paths a folder's own `.gitignore` files keep out, shared by
//! `git_folder_ignored_files` and `git_folder_ignored_folders`, each of which brings its own walk.
//!
//! No sibling unit tests: it reads the filesystem, which a unit test may not; it is proved by
//! tests/vcs/git_vcs_folder_ignored_files.rs and tests/vcs/git_vcs_folder_ignored_folders.rs.

use ccvcslib_text::cannot_read;
use ccvcslib_data::IgnoreLevel;
use ccvcslib_text::path_from_bytes;
use ccvcslib_data::VcsError;
use std::fs;
use std::path::{Path, PathBuf};

/// A question's walk: from a folder and its path relative to the walked folder, with the `.gitignore` levels above
/// it, adds what it finds to the list.
type Walk = fn(&Path, &[u8], &mut Vec<IgnoreLevel>, &mut Vec<Vec<u8>>) -> Result<(), VcsError>;

/// Checks that `dir` is a folder, runs `walk` on it from the empty relative path with no `.gitignore` levels yet, and
/// returns what `walk` found, relative to `dir`, sorted by bytes. Failed when `dir` is missing or not a folder, or
/// with whatever `walk` fails with.
pub fn walk_ignored_root(dir: &Path, walk: Walk) -> Result<Vec<PathBuf>, VcsError> {
    if !fs::metadata(dir).map_err(|error| cannot_read(dir, error))?.is_dir() {
        return Err(VcsError::Failed(format!("{} is not a folder", dir.display()).into()));
    }
    let mut found = Vec::new();
    walk(dir, &[], &mut Vec::new(), &mut found)?;
    found.sort();
    found.iter().map(|rel| path_from_bytes(rel)).collect()
}
