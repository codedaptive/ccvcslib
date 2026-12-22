//! `file_at_revision_reply`: a file's bytes at a commit read as its text.

use ccvcslib_data::VcsError;

/// The most bytes a file is read as text: a longer answer is Failed rather than text.
const MAX_FILE_BYTES: usize = 64 * 1024 * 1024;

/// The bytes `file_bytes_at_revision_reply` read, decoded as text: untrimmed, invalid UTF-8 replaced with U+FFFD, and Failed past `MAX_FILE_BYTES`.
pub fn file_at_revision_reply(bytes: Vec<u8>) -> Result<String, VcsError> {
    if bytes.len() > MAX_FILE_BYTES {
        return Err(VcsError::Failed("file larger than 64 MiB".into()));
    }
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}
