//! `TreeEntry`: one entry of a tree, as question 46 (`tree_entry`) answers it.

use super::{Revision, RevisionEntryKind};

/// The entry at a path from the root of a tree or commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeEntry {
    /// The id of the object the entry names: a file's or link's contents, a folder's tree, or the revision a nested
    /// repository is held at.
    pub id: Revision,
    /// What the entry is, `Folder` included; a link is a `Link`, never followed.
    pub kind: RevisionEntryKind,
}
