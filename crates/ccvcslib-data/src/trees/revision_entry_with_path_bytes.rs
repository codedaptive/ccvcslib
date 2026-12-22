use crate::RevisionEntry;

impl RevisionEntry {
    #[doc(hidden)]
    pub fn with_path_bytes(self, bytes: Vec<u8>) -> RevisionEntry {
        RevisionEntry { path_bytes: bytes, ..self }
    }
}
