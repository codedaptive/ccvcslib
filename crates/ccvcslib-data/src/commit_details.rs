//! `CommitDetails`: what one commit stores.

use super::{Person, Revision};

/// A commit's tree, its parents in order, its author and committer, and its message: every byte after the headers'
/// blank line as stored, or empty when the headers run to the end of the object ending in a newline (headers not
/// ending in a newline are Failed). When there is a blank line and the `encoding` header names an encoding other than
/// UTF-8, the message is git's log body re-encoded to UTF-8 (bytes kept where git does not know the encoding), and
/// such a message holding a NUL is Failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitDetails {
    pub tree: Revision,
    pub parents: Vec<Revision>,
    pub author: Person,
    pub committer: Person,
    pub message: String,
}
