//! `mode_of`: the git mode an entry of a kind is recorded with, the inverse of `kind_of_mode`.

use ccvcslib_data::RevisionEntryKind;

/// The mode git records for `kind`, the inverse of `kind_of_mode`: File 100644, ExecutableFile 100755, Link 120000,
/// NestedRepository 160000. None for Folder, which no index entry a question writes may hold.
pub fn mode_of(kind: RevisionEntryKind) -> Option<&'static str> {
    match kind {
        RevisionEntryKind::File => Some("100644"),
        RevisionEntryKind::ExecutableFile => Some("100755"),
        RevisionEntryKind::Link => Some("120000"),
        RevisionEntryKind::NestedRepository => Some("160000"),
        RevisionEntryKind::Folder => None,
    }
}
