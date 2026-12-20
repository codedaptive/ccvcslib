//! `RefPush`: one ref a `push_refs` call sets or deletes on the remote.

use super::{PushCheck, Revision};

/// The remote ref `remote_ref` set to `local`, or deleted when `local` is None, if it passes `check`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefPush {
    /// The full id the remote ref is set to; None deletes it.
    pub local: Option<Revision>,
    /// The full name of the ref on the remote (`refs/heads/x`).
    pub remote_ref: String,
    /// What the remote ref must be for the push to go ahead.
    pub check: PushCheck,
}
