use crate::RevisionEntryKind;

/// A file, link or nested repository held by a revision. Built by `RevisionEntry::new` (or by
/// `Vcs::files_at_revision`); `RevisionEntry::kind` reads which kind it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevisionEntry {
    pub(crate) kind: RevisionEntryKind,
    pub(crate) path_bytes: Vec<u8>,
    pub(crate) size: Option<u64>,
    /// The stored object's id; for a nested repository, the revision it is held at.
    pub id: String,
    /// Display path from the working copy root, with invalid UTF-8 replaced by U+FFFD. Use `path_bytes()` for lookup.
    pub path: String,
}
