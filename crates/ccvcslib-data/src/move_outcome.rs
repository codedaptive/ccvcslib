//! `MoveOutcome`: what `move_working_copy` did.
//!
//! No sibling unit tests: it is plain data with no logic; its ZITs are `move_working_copy`'s in
//! `tests/vcs/git_vcs_working_copy_writes.rs`.

/// Whether the working copy moved from one tree to the other.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MoveOutcome {
    /// The index and files now hold the second tree; local edits to paths the move leaves alone are kept.
    Moved,
    /// Nothing changed: `paths` names every path in the way, from the top of the working copy, sorted, with no
    /// repeats and never empty.
    Refused { paths: Vec<String> },
}
