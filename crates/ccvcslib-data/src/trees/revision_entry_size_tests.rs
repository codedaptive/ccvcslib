// codechi:test zut
use crate::{RevisionEntry, RevisionEntryKind::*};

#[test]
fn new_entries_have_unknown_size() {
    for kind in [File, ExecutableFile, Link, NestedRepository] {
        assert_eq!(RevisionEntry::new(kind, "abc123", "src/a.rs").size(), None, "{kind:?}");
    }
}
