//! `RevisionEntry`: one entry a revision holds, as `Vcs::files_at_revision` lists it.

use crate::RevisionEntryKind;

/// A file, link or nested repository held by a revision. Built by `RevisionEntry::new` (or by
/// `Vcs::files_at_revision`); `RevisionEntry::kind` reads which kind it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevisionEntry {
    pub(crate) kind: RevisionEntryKind,
    /// The stored object's id; for a nested repository, the revision it is held at.
    pub id: String,
    /// The entry's path from the top of the working copy, its folders separated by `/`.
    pub path: String,
}
