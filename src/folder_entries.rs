//! `folder_entries`: one folder's entries in a folder walk, with their relative paths as bytes.
//!
//! No sibling unit tests: it reads the filesystem, which a unit test may not; it is proved by
//! tests/vcs/git_vcs_folder_ignored_files.rs and tests/vcs/git_vcs_folder_ignored_folders.rs.

use super::cannot_read::cannot_read;
use super::VcsError;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

/// `folder`'s entries but `.git` and `.jj`: each one's path, its path relative to the walked folder as `/`-separated
/// bytes (`rel` being `folder`'s), and whether it is a real folder by its own metadata (a link, even to a folder, is
/// not).
pub(crate) fn folder_entries(folder: &Path, rel: &[u8]) -> Result<Vec<(PathBuf, Vec<u8>, bool)>, VcsError> {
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
