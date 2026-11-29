//! `IndexTreeOutcome`: what `index_as_tree` wrote.
//!
//! No sibling unit tests: it is plain data with no logic; its ZITs are `index_as_tree`'s in
//! `tests/vcs/git_vcs_tree_writes.rs`.

use super::Revision;

/// The index as one tree, or why it cannot be one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IndexTreeOutcome {
    /// The tree the index holds.
    Tree(Revision),
    /// The index holds unmerged paths, named here, so it cannot be written as one tree.
    Unmerged(Vec<String>),
}
