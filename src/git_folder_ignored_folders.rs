//! `git_folder_ignored_folders`: the topmost folders under a folder that its own `.gitignore` files keep out, read
//! from files only; no git runs.
//!
//! No sibling unit tests: it reads the filesystem, which a unit test may not; its matcher (`levels_exclude`) has its
//! own, and its reads (`read_ignore_level`, `folder_entries`, `holds_git`) live in their own files; it is proved by
//! tests/vcs/git_vcs_folder_ignored_folders.rs.

use super::cannot_read::cannot_read;
use super::folder_entries::folder_entries;
use super::holds_git::holds_git;
use super::ignore_level::IgnoreLevel;
use super::levels_exclude::levels_exclude;
use super::path_from_bytes::path_from_bytes;
use super::read_ignore_level::read_ignore_level;
use super::VcsError;
use std::fs;
use std::path::{Path, PathBuf};

/// The folders under `dir` that the `.gitignore` files in `dir` and its sub-folders exclude, each the topmost such
/// folder (none of its parents below `dir` excluded), relative to `dir` and sorted by bytes; `dir` itself is never
/// listed. A link is not a folder: never listed, never followed. An entry named `.git` or `.jj` is skipped at any
/// depth; a sub-folder holding a `.git` entry is judged as any folder but never entered. Failed when `dir` is missing
/// or not a folder, or when a `.gitignore`, a folder or an entry cannot be read.
pub(crate) fn git_folder_ignored_folders(dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
    if !fs::metadata(dir).map_err(|error| cannot_read(dir, error))?.is_dir() {
        return Err(VcsError::Failed(format!("{} is not a folder", dir.display()).into()));
    }
    let mut found = Vec::new();
    walk(dir, &[], &mut Vec::new(), &mut found)?;
    found.sort();
    found.iter().map(|rel| path_from_bytes(rel)).collect()
}

/// Reads `folder`'s `.gitignore` (none when NotFound) as the deepest level, then judges each sub-folder: an excluded
/// one is listed and not entered, since nothing under it can be let back in; one holding a `.git` is another
/// repository and not entered; any other is walked the same way.
fn walk(folder: &Path, rel: &[u8], levels: &mut Vec<IgnoreLevel>, found: &mut Vec<Vec<u8>>) -> Result<(), VcsError> {
    levels.push(read_ignore_level(folder, rel)?);
    for (path, child_rel, is_folder) in folder_entries(folder, rel)? {
        if !is_folder {
            continue;
        }
        if levels_exclude(levels, &child_rel, true) {
            found.push(child_rel);
        } else if !holds_git(&path) {
            walk(&path, &child_rel, levels, found)?;
        }
    }
    levels.pop();
    Ok(())
}
