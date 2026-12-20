//! `TreeEntryAt`: one entry `tree_of_entries` writes, at its path from the root of the new tree.
//!
//! No sibling unit tests: it is plain data with no logic; its ZITs are `tree_of_entries_*` in
//! `tests/vcs/git_vcs_tree_writes.rs`.

use super::{Revision, RevisionEntryKind};

/// An entry of the tree `tree_of_entries` writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeEntryAt {
    /// Where the entry sits, from the root of the tree, its folders separated by `/`; the folders are made from the
    /// path's parts.
    pub path: String,
    /// What the entry is: `File`, `ExecutableFile`, `Link` or `NestedRepository` (`Folder` is refused).
    pub kind: RevisionEntryKind,
    /// The full id of the object the entry names: a file's or link's contents, or the revision a nested repository
    /// is held at.
    pub id: Revision,
}
