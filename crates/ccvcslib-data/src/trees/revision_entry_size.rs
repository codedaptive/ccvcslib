use crate::RevisionEntry;

impl RevisionEntry {
    /// Stored bytes (a link's target length), or `None` for a nested repository or unknown size.
    pub fn size(&self) -> Option<u64> {
        self.size
    }
}
