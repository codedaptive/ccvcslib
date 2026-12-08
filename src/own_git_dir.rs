//! `own_git_dir`: the git dir a folder's own `.git` entry leads to, read from files only; no git runs.
//!
//! No sibling unit tests: it reads the filesystem, which a unit test may not; its reads (`read_dot_git_entry`,
//! `gitdir_target`) have their own; it is proved by tests/vcs/git_vcs_is_sparse.rs and
//! tests/vcs/git_vcs_sparse_leaves_out.rs.

use super::dot_git_entry::DotGitEntry;
use super::gitdir_target::gitdir_target;
use super::read_dot_git_entry::read_dot_git_entry;
use std::path::{Path, PathBuf};

/// `dir`'s own git dir: `dir/.git` for a folder, a pointer's target joined to `dir`; None otherwise.
pub(crate) fn own_git_dir(dir: &Path) -> Option<PathBuf> {
    match read_dot_git_entry(dir) {
        DotGitEntry::Folder => Some(dir.join(".git")),
        DotGitEntry::Pointer(text) => gitdir_target(&text).map(|target| dir.join(target)),
        DotGitEntry::Absent => None,
    }
}
