//! `WorktreeLink`: what a folder's own `.git` entry says, as `Vcs::worktree_link` answers it.
//!
//! No sibling unit tests: it is plain data with no logic; what it carries is tested through `worktree_link` in
//! `tests/vcs/git_vcs_worktree_link.rs`.

use std::path::PathBuf;

/// The answer of question 82, `worktree_link`, read from files only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorktreeLink {
    /// Nothing at `dir/.git`: the entry's own metadata, links not followed, reports it missing.
    Absent,
    /// A folder there, a link to one included.
    Folder,
    /// A file there whose first line, trailing whitespace dropped, is `gitdir: ` and a target. Neither folder is
    /// checked to exist.
    Linked {
        /// The target, joined to `dir` when relative, `.` and `..` removed by name (no link followed).
        admin: PathBuf,
        /// `<admin>/commondir`'s first line, joined to `admin` the same way; None when that file cannot be read or
        /// its first line is empty.
        common: Option<PathBuf>,
    },
    /// Something is there that is none of these: a link whose target cannot be reached, an unreadable file, a first
    /// line that is not `gitdir: ` and a target, an entry that is neither file nor folder. It is present, never
    /// `Absent`.
    Unknown,
}
