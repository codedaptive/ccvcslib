// codechi:test zut
use crate::{RevisionEntry, RevisionEntryKind};

#[test]
fn with_path_bytes_only_changes_bytes() {
    let entry = RevisionEntry::new(RevisionEntryKind::Link, "abc123", "caf\u{fffd}")
        .with_size(Some(8))
        .with_path_bytes(b"caf\xe9".to_vec());
    assert_eq!(entry.path_bytes(), b"caf\xe9");
    assert_eq!((entry.kind(), entry.size()), (RevisionEntryKind::Link, Some(8)));
    assert_eq!((entry.id.as_str(), entry.path.as_str()), ("abc123", "caf\u{fffd}"));
}
