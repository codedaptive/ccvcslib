//! `PushOutcome`: what one `RefPush` of a `push_refs` call did.

use super::PushRefusal;

/// The outcome of one push, in the order the pushes were given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PushOutcome {
    /// The remote ref was set, created or deleted.
    Pushed,
    /// The remote ref was already at the pushed id.
    UpToDate,
    /// The push was refused; the remote ref is unchanged.
    Refused(PushRefusal),
}
