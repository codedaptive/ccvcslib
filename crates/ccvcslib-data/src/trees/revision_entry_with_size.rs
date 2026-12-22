use crate::RevisionEntry;

impl RevisionEntry {
    /// Returns this entry with the supplied stored size in bytes.
    #[doc(hidden)]
    pub fn with_size(self, size: Option<u64>) -> RevisionEntry {
        RevisionEntry { size, ..self }
    }
}
