//! `check_full_revision_id`: the refusal of a revision argument that is not a full id.

use super::is_full_revision_id::is_full_revision_id;
use ccvcslib_data::{Revision, VcsError};

/// Ok when `id` is a full id (`is_full_revision_id`: 40 or 64 hex digits and nothing else), else
/// Failed("not a revision id") with no exit status, which the question answers before git runs.
pub fn check_full_revision_id(id: &Revision) -> Result<(), VcsError> {
    if is_full_revision_id(&id.0) {
        Ok(())
    } else {
        Err(VcsError::Failed("not a revision id".into()))
    }
}
