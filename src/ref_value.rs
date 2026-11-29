//! `RefValue`: one ref and the id it points at.

use super::Revision;

/// A ref as git lists it: its name as printed (a full name such as `refs/heads/main`, or `HEAD` where a remote
/// lists it) and the object id it points at, an annotated tag's own id unpeeled.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RefValue {
    /// The ref's name as git printed it.
    pub name: String,
    /// The object id the ref points at.
    pub id: Revision,
}
