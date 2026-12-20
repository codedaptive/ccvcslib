//! `PushCheck`: the check the remote ref must pass for a `RefPush` to go ahead.

/// What the remote ref must be before `push_refs` moves or deletes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PushCheck {
    /// The remote ref may only move forward: its current id must be an ancestor of the new one. Never forced; a delete
    /// under it is refused before anything runs.
    FastForwardOnly,
    /// The remote ref must not exist. A delete needs `At`; under the other two it is refused before anything runs.
    MustNotExist,
    /// The remote ref must be at this full id; then any move, or a delete, is allowed.
    At(super::Revision),
}
