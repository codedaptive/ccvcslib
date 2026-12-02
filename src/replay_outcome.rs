//! `ReplayOutcome`: what `replay_onto` proposes.
//!
//! No sibling unit tests: it is plain data with no logic; its ZITs are `replay_onto`'s in
//! `tests/vcs/git_vcs_tree_writes.rs`.

use super::RefMove;

/// The ref moves the replay proposes, or a conflict; either way no ref has moved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReplayOutcome {
    /// The commits were replayed and written; each move takes a ref from its old id to its replayed one, ready to
    /// give `move_refs` (question 52).
    Moves(Vec<RefMove>),
    /// A commit could not be replayed without a conflict.
    Conflicted,
}
