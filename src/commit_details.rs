//! `CommitDetails`: what one commit stores.

use super::{Person, Revision};

/// A commit's tree, its parents in order, its author and committer, and its message, every byte after the headers'
/// blank line, exactly as stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitDetails {
    pub tree: Revision,
    pub parents: Vec<Revision>,
    pub author: Person,
    pub committer: Person,
    pub message: String,
}
