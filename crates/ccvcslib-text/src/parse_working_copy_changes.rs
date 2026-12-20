//! `parse_working_copy_changes`: `git status --porcelain=v2 -z --no-renames` output as changed, untracked and
//! conflicted paths.

use super::path_from_bytes::path_from_bytes;
use ccvcslib_data::{VcsError, WorkingCopyChanges};

/// Each NUL-ended record (empty ones skipped) goes to one list, in the order printed: `1` (eight fields, then the
/// path) to `changed`, `u` (ten fields, then the path) to `conflicted`, `?` (then the path) to `untracked`. The path
/// is the rest of the record, its own spaces kept, its bytes as `path_from_bytes` reads them. Any other record (`2`
/// never comes with `--no-renames`, `!` never without `--ignored`), or one whose path is missing or empty, is
/// Failed naming it.
pub fn parse_working_copy_changes(status: &[u8]) -> Result<WorkingCopyChanges, VcsError> {
    let mut changes = WorkingCopyChanges::default();
    for record in status.split(|&byte| byte == 0).filter(|record| !record.is_empty()) {
        let (list, fields) = match record.get(..2) {
            Some(b"1 ") => (&mut changes.changed, 9),
            Some(b"u ") => (&mut changes.conflicted, 11),
            Some(b"? ") => (&mut changes.untracked, 2),
            _ => return Err(not_a_record(record)),
        };
        match record.splitn(fields, |&byte| byte == b' ').nth(fields - 1) {
            Some(path) if !path.is_empty() => list.push(path_from_bytes(path)?),
            _ => return Err(not_a_record(record)),
        }
    }
    Ok(changes)
}

/// Failed naming the record.
fn not_a_record(record: &[u8]) -> VcsError {
    VcsError::Failed(format!("not a status record: {:?}", String::from_utf8_lossy(record)).into())
}
