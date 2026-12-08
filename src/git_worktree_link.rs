//! `git_worktree_link`: what a folder's own `.git` entry says, read from files only; no git runs.
//!
//! No sibling unit tests: it reads the filesystem, which a unit test may not; its reads (`gitdir_first_line`,
//! `normalize_by_name`, `common_dir`) have their own; it is proved by tests/vcs/git_vcs_worktree_link.rs.

use super::common_dir::common_dir;
use super::gitdir_first_line::gitdir_first_line;
use super::normalize_by_name::normalize_by_name;
use super::{VcsError, WorktreeLink};
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

/// `dir/.git` by its own metadata (links not followed): missing (NotFound, or NotADirectory when a part of `dir` is a
/// file) is Absent, any other error Unknown. Then by the metadata of what it leads to: an unreachable link target is
/// Unknown, a folder Folder, and a file whose `gitdir_first_line` names a target Linked, with `admin` the target
/// joined to `dir` and `common` read from `<admin>/commondir` by `common_dir`, both resolved by name, neither checked
/// to exist; an unreadable file, other text, or an entry that is neither file nor folder is Unknown. It answers where
/// git fails, as in a half-removed worktree, so it never errs.
pub(crate) fn git_worktree_link(dir: &Path) -> Result<WorktreeLink, VcsError> {
    let dot_git = dir.join(".git");
    if let Err(error) = fs::symlink_metadata(&dot_git) {
        return Ok(match error.kind() {
            ErrorKind::NotFound | ErrorKind::NotADirectory => WorktreeLink::Absent,
            _ => WorktreeLink::Unknown,
        });
    }
    let Ok(metadata) = fs::metadata(&dot_git) else { return Ok(WorktreeLink::Unknown) };
    if metadata.is_dir() {
        return Ok(WorktreeLink::Folder);
    }
    if !metadata.is_file() {
        return Ok(WorktreeLink::Unknown);
    }
    let Ok(bytes) = fs::read(&dot_git) else { return Ok(WorktreeLink::Unknown) };
    let Some(target) = gitdir_first_line(&bytes) else { return Ok(WorktreeLink::Unknown) };
    let admin = normalize_by_name(&dir.join(target));
    let common = fs::read(admin.join("commondir")).ok().and_then(|bytes| common_dir(&admin, &bytes));
    Ok(WorktreeLink::Linked { admin, common })
}
