// codechi:test zut
use crate::{RevisionEntry, RevisionEntryKind};

#[test]
fn path_bytes_keeps_the_stored_name() {
    let mut entry = RevisionEntry::new(RevisionEntryKind::File, "abc123", "src/café");
    entry.path.clear();
    assert_eq!(entry.path_bytes(), b"src/caf\xc3\xa9");
}
