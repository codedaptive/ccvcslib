use crate::tree::{kind_of_mode, ls_tree_record};
use ccvcslib_data::{RevisionEntry, RevisionEntryKind, VcsError};

/// Reads the NUL-delimited entries of `git ls-tree -r -l -z` in listing order.
pub fn parse_tree_listing(stdout: &[u8]) -> Result<Vec<RevisionEntry>, VcsError> {
    stdout.split(|byte| *byte == 0).filter(|record| !record.is_empty()).map(entry).collect()
}

fn entry(bytes: &[u8]) -> Result<RevisionEntry, VcsError> {
    let bad = || VcsError::Failed(format!("ls-tree record {:?}", String::from_utf8_lossy(bytes)).into());
    let (mode, _type, id, size, path) = ls_tree_record(bytes)?;
    let kind = kind_of_mode(mode).ok_or_else(bad)?;
    let size = match kind {
        RevisionEntryKind::NestedRepository => None,
        _ if size.bytes().all(|byte| byte.is_ascii_digit()) => Some(size.parse().map_err(|_| bad())?),
        _ => return Err(bad()),
    };
    Ok(RevisionEntry::new(kind, id, String::from_utf8_lossy(path))
        .with_size(size)
        .with_path_bytes(path.to_vec()))
}
