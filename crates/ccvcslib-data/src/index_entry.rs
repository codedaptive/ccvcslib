//! `IndexEntry`: one entry of the index, as `Vcs::index_entries` lists it.
//!
//! No sibling unit tests: it is plain data with no logic; what it carries is tested through `index_entries` in
//! `tests/vcs/git_vcs_index_entries.rs`.

use super::{Revision, RevisionEntryKind};
use std::path::PathBuf;

/// An index entry: its path, kind, object and merge stage, as git records it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexEntry {
    /// The path relative to the top of the working copy; on unix the bytes git printed, as they are.
    pub path: PathBuf,
    /// The kind the entry's mode names (100644 File, 100755 ExecutableFile, 120000 Link, 160000 NestedRepository).
    pub kind: RevisionEntryKind,
    /// The id of the object the entry records: a blob, or for a nested repository the commit it pins.
    pub id: Revision,
    /// The merge stage: 0 for a merged path; 1, 2 and 3 for an unmerged path's base, ours and theirs.
    pub stage: u8,
}
