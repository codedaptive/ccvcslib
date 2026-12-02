//! `read_dot_git_entry`: read a folder's own `.git` entry from the filesystem.

use super::dot_git_entry::DotGitEntry;
use std::fs;
use std::path::Path;

/// What `dir/.git` is: a folder, a file's text, or absent. Metadata follows symlinks; a file's text is decoded
/// lossily (one U+FFFD per maximal invalid subpart); an unreadable file counts as absent.
pub(crate) fn read_dot_git_entry(dir: &Path) -> DotGitEntry {
    let git_path = dir.join(".git");
    match fs::metadata(&git_path) {
        Ok(metadata) if metadata.is_dir() => DotGitEntry::Folder,
        Ok(metadata) if metadata.is_file() => fs::read(&git_path).map_or(DotGitEntry::Absent, |bytes| {
            DotGitEntry::Pointer(String::from_utf8_lossy(&bytes).into_owned())
        }),
        _ => DotGitEntry::Absent,
    }
}
