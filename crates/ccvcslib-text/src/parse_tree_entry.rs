//! `parse_tree_entry`: the entry at one path, read from the records of a non-recursive `git ls-tree -z`.

use super::is_full_revision_id::is_full_revision_id;
use super::kind_of_mode::kind_of_mode;
use super::ls_tree_record_bytes::ls_tree_record_bytes;
use ccvcslib_data::{Revision, RevisionEntryKind, TreeEntry, VcsError};

/// The records of a non-recursive `git ls-tree -z <tree> -- <paths...>` (one path or many; `--full-tree` or not), each
/// `<mode> SP <type> SP <id> TAB <path> NUL` (with `-z` the path is git's bytes unquoted, so the first tab ends the
/// header): the entry of the one record whose path bytes equal `path`'s, None when no record's do. Paths are compared
/// as bytes, so a name that is not UTF-8 is found when asked by its bytes. Its kind is `kind_of_mode`'s, plus 040000
/// as `Folder`: a non-recursive listing names a folder by its own record, which `kind_of_mode` (kept to the four modes
/// the file listings hold) does not map. A record `ls_tree_record_bytes` refuses (no tab, a header that is not UTF-8
/// or not three fields, no id, no path) is its Failed; one without a full id, or with any other mode, is Failed naming
/// the record the same way.
pub fn parse_tree_entry(stdout: &[u8], path: impl AsRef<[u8]>) -> Result<Option<TreeEntry>, VcsError> {
    let mut found = None;
    for record in stdout.split(|byte| *byte == 0).filter(|record| !record.is_empty()) {
        let (entry, record_path) = entry(record)?;
        if record_path == path.as_ref() {
            found = Some(entry);
        }
    }
    Ok(found)
}

/// One record as its entry and its path.
fn entry(bytes: &[u8]) -> Result<(TreeEntry, &[u8]), VcsError> {
    let bad = || VcsError::Failed(format!("ls-tree record {:?}", String::from_utf8_lossy(bytes)).into());
    let (mode, _type, id, path) = ls_tree_record_bytes(bytes)?;
    let kind = match mode {
        "040000" => Some(RevisionEntryKind::Folder),
        other => kind_of_mode(other),
    };
    match kind {
        Some(kind) if is_full_revision_id(id) => Ok((TreeEntry { id: Revision(id.to_string()), kind }, path)),
        _ => Err(bad()),
    }
}
