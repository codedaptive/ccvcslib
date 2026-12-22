use crate::RevisionEntry;

impl RevisionEntry {
    /// The exact stored path from the working copy root, with `/` between folders.
    pub fn path_bytes(&self) -> &[u8] {
        &self.path_bytes
    }
}
