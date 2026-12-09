//! `read_ignore_level`: one folder's `.gitignore`, read as the level its walk applies.
//!
//! No sibling unit tests: it reads the filesystem, which a unit test may not; its parser (`parse_ignore_file`) has
//! its own; it is proved by tests/vcs/git_vcs_folder_ignored_files.rs and
//! tests/vcs/git_vcs_folder_ignored_folders.rs.

use super::cannot_read::cannot_read;
use super::ignore_level::IgnoreLevel;
use super::parse_ignore_file::parse_ignore_file;
use super::VcsError;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

/// `folder`'s `.gitignore` as a level: its patterns (none when the file is NotFound) and where `folder`'s own
/// relative paths start inside a path relative to the walked folder, `rel` being `folder`'s path in it. Failed when
/// the `.gitignore` exists but cannot be read.
pub(crate) fn read_ignore_level(folder: &Path, rel: &[u8]) -> Result<IgnoreLevel, VcsError> {
    let rules = folder.join(".gitignore");
    let patterns = match fs::read(&rules) {
        Ok(bytes) => parse_ignore_file(&bytes),
        Err(error) if error.kind() == ErrorKind::NotFound => Vec::new(),
        Err(error) => return Err(cannot_read(&rules, error)),
    };
    Ok((if rel.is_empty() { 0 } else { rel.len() + 1 }, patterns))
}
