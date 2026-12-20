// codechi:test zut
//! Unit tests of `mode_of`: each kind's git mode, and none for Folder.

use crate::mode_of::mode_of;
use ccvcslib_data::RevisionEntryKind;

#[test]
fn mode_of_gives_each_kind_its_git_mode_and_folder_none() {
    let rows = [
        (RevisionEntryKind::File, Some("100644")),
        (RevisionEntryKind::ExecutableFile, Some("100755")),
        (RevisionEntryKind::Link, Some("120000")),
        (RevisionEntryKind::NestedRepository, Some("160000")),
        (RevisionEntryKind::Folder, None),
    ];
    for (kind, mode) in rows {
        assert_eq!(mode_of(kind), mode, "kind {kind:?}");
    }
}
