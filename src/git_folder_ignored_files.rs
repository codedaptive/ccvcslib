//! `git_folder_ignored_files`: the files under a folder that its own `.gitignore` files keep out, read from files
//! only; no git runs.
//!
//! No sibling unit tests: it reads the filesystem, which a unit test may not; its matcher (`parse_ignore_file`,
//! `ignore_verdict`) has its own; it is proved by tests/vcs/git_vcs_folder_ignored_files.rs.

use super::cannot_read::cannot_read;
use super::ignore_pattern::IgnorePattern;
use super::ignore_verdict::ignore_verdict;
use super::parse_ignore_file::parse_ignore_file;
use super::path_from_bytes::path_from_bytes;
use super::VcsError;
use std::ffi::OsStr;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// The rules of one `.gitignore`: where its folder's relative paths start inside a path relative to `dir`, and its
/// patterns.
type Level = (usize, Vec<IgnorePattern>);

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
fn walk(folder: &Path, rel: &[u8], levels: &mut Vec<Level>, found: &mut Vec<Vec<u8>>) -> Result<(), VcsError> {
    let rules = folder.join(".gitignore");
    let patterns = match fs::read(&rules) {
        Ok(bytes) => parse_ignore_file(&bytes),
        Err(error) if error.kind() == ErrorKind::NotFound => Vec::new(),
        Err(error) => return Err(cannot_read(&rules, error)),
    };
    levels.push((if rel.is_empty() { 0 } else { rel.len() + 1 }, patterns));
    for (path, child_rel, is_folder) in entries(folder, rel)? {
        let excluded = levels
            .iter()
            .rev()
            .find_map(|(start, patterns)| ignore_verdict(patterns, &child_rel[*start..], is_folder))
            == Some(true);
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
    for (path, child_rel, is_folder) in entries(folder, rel)? {
        if !is_folder {
            found.push(child_rel);
        } else if !holds_git(&path) {
            list_all(&path, &child_rel, found)?;
        }
    }
    Ok(())
}

/// `folder`'s entries but `.git` and `.jj`: each one's path, its path relative to `dir` as `/`-separated bytes, and
/// whether it is a real folder by its own metadata (a link, even to a folder, is not).
fn entries(folder: &Path, rel: &[u8]) -> Result<Vec<(PathBuf, Vec<u8>, bool)>, VcsError> {
    let mut out = Vec::new();
    for entry in fs::read_dir(folder).map_err(|error| cannot_read(folder, error))? {
        let path = entry.map_err(|error| cannot_read(folder, error))?.path();
        let Some(name) = path.file_name() else { continue };
        if name == ".git" || name == ".jj" {
            continue;
        }
        let is_folder = fs::symlink_metadata(&path).map_err(|error| cannot_read(&path, error))?.is_dir();
        let mut child_rel = rel.to_vec();
        if !child_rel.is_empty() {
            child_rel.push(b'/');
        }
        child_rel.extend_from_slice(name_bytes(name, &path)?);
        out.push((path, child_rel, is_folder));
    }
    Ok(out)
}

/// Whether `folder` holds a `.git` entry of any kind, which makes it another repository.
fn holds_git(folder: &Path) -> bool {
    fs::symlink_metadata(folder.join(".git")).is_ok()
}

/// The bytes of a file name: on unix a name is any bytes, so they are taken as they are.
#[cfg(unix)]
fn name_bytes<'a>(name: &'a OsStr, _path: &Path) -> Result<&'a [u8], VcsError> {
    Ok(std::os::unix::ffi::OsStrExt::as_bytes(name))
}

/// The bytes of a file name, which must be Unicode: off unix a name is not raw bytes, and a lossy decode would name
/// a different file. Failed naming `path` when it is not.
#[cfg(not(unix))]
fn name_bytes<'a>(name: &'a OsStr, path: &Path) -> Result<&'a [u8], VcsError> {
    name.to_str()
        .map(str::as_bytes)
        .ok_or_else(|| VcsError::Failed(format!("{} is not valid Unicode", path.display()).into()))
}
