//! `Expected`: the value a ref must have for a `RefMove` to go ahead.

/// What a ref must be before `move_refs` moves it: absent, or at one full id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expected {
    /// The ref must not exist.
    MustNotExist,
    /// The ref must point at this full id.
    At(super::Revision),
}
