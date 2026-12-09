//! `git_folder_ignored_files`: the files under a folder that its own `.gitignore` files keep out, read from files
//! only; no git runs.
//!
//! No sibling unit tests: it reads the filesystem, which a unit test may not; its matcher (`levels_exclude`) has its
//! own, and its reads (`read_ignore_level`, `folder_entries`, `holds_git`) live in their own files; it is proved by
//! tests/vcs/git_vcs_folder_ignored_files.rs.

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

/// The files under `dir` that the `.gitignore` files in `dir` and its sub-folders exclude, each relative to `dir`,
/// sorted by bytes. Rules are tried from the deepest `.gitignore` up to `dir`'s own, and the first that has a verdict
/// on a path decides it; a folder's `.gitignore` applies to what is inside it, not to the folder. Every file under an
/// excluded folder is listed. Links are files and never followed; an entry named `.git` or `.jj` is skipped, at any
/// depth, whatever the rules say, and a sub-folder holding a `.git` entry is not entered. Failed when `dir` is missing
/// or not a folder, or when a `.gitignore`, a folder or an entry cannot be read.
pub(crate) fn git_folder_ignored_files(dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
    if !fs::metadata(dir).map_err(|error| cannot_read(dir, error))?.is_dir() {
        return Err(VcsError::Failed(format!("{} is not a folder", dir.display()).into()));
    }
    let mut found = Vec::new();
    walk(dir, &[], &mut Vec::new(), &mut found)?;
    found.sort();
    found.iter().map(|rel| path_from_bytes(rel)).collect()
}

/// Reads `folder`'s `.gitignore` (none when NotFound) as the deepest level, then sorts each entry: an excluded file
/// is listed, an excluded folder has all its files listed, a folder that is not excluded is walked the same way.
fn walk(folder: &Path, rel: &[u8], levels: &mut Vec<IgnoreLevel>, found: &mut Vec<Vec<u8>>) -> Result<(), VcsError> {
    levels.push(read_ignore_level(folder, rel)?);
    for (path, child_rel, is_folder) in folder_entries(folder, rel)? {
        let excluded = levels_exclude(levels, &child_rel, is_folder);
        match (is_folder, excluded) {
            (true, _) if holds_git(&path) => {}
            (true, true) => list_all(&path, &child_rel, found)?,
            (true, false) => walk(&path, &child_rel, levels, found)?,
            (false, true) => found.push(child_rel),
            (false, false) => {}
        }
    }
    levels.pop();
    Ok(())
}

/// Lists every file under the excluded `folder`, reading no `.gitignore`: nothing re-includes a path under an
/// excluded folder.
fn list_all(folder: &Path, rel: &[u8], found: &mut Vec<Vec<u8>>) -> Result<(), VcsError> {
    for (path, child_rel, is_folder) in folder_entries(folder, rel)? {
        if !is_folder {
            found.push(child_rel);
        } else if !holds_git(&path) {
            list_all(&path, &child_rel, found)?;
        }
    }
    Ok(())
}
