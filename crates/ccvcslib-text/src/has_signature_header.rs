//! `has_signature_header`: whether a commit object's stored bytes hold a signature header.

use super::commit_headers::commit_headers;
use ccvcslib_data::VcsError;

/// `object` is a commit's stored bytes (question 78 reads them from `git cat-file --batch` through `commit_object`),
/// its headers read as question 39 reads them (`commit_headers`). True when a header's key, the bytes before its
/// first space, is exactly `gpgsig` or `gpgsig-sha256`. A continuation line starts with a space, so its key is empty
/// and it never counts: the signature lines embedded in a `mergetag` header do not, nor does a message line after the
/// blank line. Headers not ending in a newline are Failed.
pub fn has_signature_header(object: &[u8]) -> Result<bool, VcsError> {
    let (fields, _) = commit_headers(object)?;
    Ok(fields.iter().any(|&(key, _)| key == b"gpgsig" || key == b"gpgsig-sha256"))
}
