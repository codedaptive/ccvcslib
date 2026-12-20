//! `parse_tree_listing`: the records of `git ls-tree -r -z` as revision entries.

use super::kind_of_mode::kind_of_mode;
use super::ls_tree_record::ls_tree_record;
use ccvcslib_data::{RevisionEntry, VcsError};

/// The records of `git ls-tree -r -z --full-tree <revision>`, in git's order: each `<mode> SP <type> SP <id> TAB
/// <path> NUL`, split by `ls_tree_record`, whose Failed for a malformed record is this one's. Each entry takes its
/// kind from its mode by `kind_of_mode`; a mode other than 100644, 100755, 120000 or 160000 is Failed naming the
/// record too: git writes only these four modes, so its listings print them for every entry git wrote; a tree or
/// index another tool wrote can hold another mode, and this fails on it.
pub fn parse_tree_listing(stdout: &[u8]) -> Result<Vec<RevisionEntry>, VcsError> {
    stdout.split(|byte| *byte == 0).filter(|record| !record.is_empty()).map(entry).collect()
}

/// One record as its entry.
fn entry(bytes: &[u8]) -> Result<RevisionEntry, VcsError> {
    let bad = || VcsError::Failed(format!("ls-tree record {:?}", String::from_utf8_lossy(bytes)).into());
    let (mode, _type, id, path) = ls_tree_record(bytes)?;
    Ok(RevisionEntry::new(kind_of_mode(mode).ok_or_else(bad)?, id, path))
}
