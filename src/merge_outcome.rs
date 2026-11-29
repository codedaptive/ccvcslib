//! `MergeOutcome`: what `merge_trees` wrote.
//!
//! No sibling unit tests: it is plain data with no logic; its ZITs are `merge_trees`' in
//! `tests/vcs/git_vcs_tree_writes.rs`.

use super::Revision;

/// The merged tree, written whether or not the merge was clean.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MergeOutcome {
    /// The two sides merged with no conflict; `tree` is the merged tree.
    Clean { tree: Revision },
    /// The merge left conflicts: `tree` is the merged tree as the system wrote it, and `paths` names each
    /// conflicted path, which may be absent from `tree` (a rename on both sides).
    Conflicted { tree: Revision, paths: Vec<String> },
}
