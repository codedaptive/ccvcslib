//! `MoveRefsOutcome`: what a `move_refs` transaction did.

/// Either every ref moved, or none did because one was not at its expected value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MoveRefsOutcome {
    /// Every ref moved.
    Moved,
    /// Nothing moved: `name` is the first ref, in the order given, that was not at its expected value.
    Stale { name: String },
}
