//! `parse_revision_lines`: a list of commits, one full id per line.

use super::is_full_revision_id::is_full_revision_id;
use ccvcslib_data::{Revision, VcsError};

/// `text` split at line feeds, each line a full object id, in order; no output is an empty list. Any other line is
/// Failed, so an answer that is not a list of ids is never read as one.
pub fn parse_revision_lines(text: &str) -> Result<Vec<Revision>, VcsError> {
    text.split_terminator('\n')
        .map(|line| {
            if is_full_revision_id(line) {
                Ok(Revision(line.to_string()))
            } else {
                Err(VcsError::Failed(format!("unexpected revision line {line:?}").into()))
            }
        })
        .collect()
}
