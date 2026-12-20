//! `parse_patch_id`: the patch id in `git patch-id` output.

use super::is_full_revision_id::is_full_revision_id;
use ccvcslib_data::VcsError;

/// `git patch-id` prints `<patch id> <commit id>` per patch, nothing for none. Blank text is None; otherwise the
/// first whitespace-separated field, which must be a full id (40 or 64 hex digits), else Failed("not a patch id").
pub fn parse_patch_id(text: &str) -> Result<Option<String>, VcsError> {
    match text.split_whitespace().next() {
        None => Ok(None),
        Some(field) if is_full_revision_id(field) => Ok(Some(field.to_string())),
        Some(_) => Err(VcsError::Failed("not a patch id".into())),
    }
}
