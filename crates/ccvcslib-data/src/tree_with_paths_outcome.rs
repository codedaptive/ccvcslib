//! `TreeWithPathsOutcome`: what `tree_with_paths` wrote, or why it wrote nothing.
//!
//! No sibling unit tests: it is plain data with no logic; its ZITs are `tree_with_paths`' in
//! `tests/vcs/git_vcs_tree_writes.rs`.

use super::{Revision, TreeWithPathsRefusal};

/// The new tree, or the refusal that stopped it before anything was written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TreeWithPathsOutcome {
    /// `base`'s tree with each path taking its entry from `from`, a path `from` lacks removed.
    Tree(Revision),
    /// A path that cannot be taken, found before anything was written.
    Refused(TreeWithPathsRefusal),
}
