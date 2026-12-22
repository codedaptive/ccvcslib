use crate::{RevisionEntry, RevisionEntryKind};

impl RevisionEntry {
    /// An entry of the given kind, id and path with unknown size.
    pub fn new(kind: RevisionEntryKind, id: impl Into<String>, path: impl Into<String>) -> RevisionEntry {
        let path = path.into();
        RevisionEntry { kind, size: None, id: id.into(), path_bytes: path.as_bytes().to_vec(), path }
    }
}
