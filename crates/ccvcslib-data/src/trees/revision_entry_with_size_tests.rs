// codechi:test zut
use crate::{RevisionEntry, RevisionEntryKind::File};

#[test]
fn with_size_only_changes_size() {
    let mut entry = RevisionEntry::new(File, "abc123", "src/a.rs");
    for size in [Some(0), Some(4_294_967_296), None] {
        entry = entry.with_size(size);
        assert_eq!(entry.size(), size);
        assert_eq!((entry.kind(), entry.id.as_str(), entry.path.as_str()), (File, "abc123", "src/a.rs"), "{size:?}");
    }
}
