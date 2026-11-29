//! `TreeWithPathsRefusal`: why `tree_with_paths` took none of its paths.
//!
//! No sibling unit tests: it is plain data with no logic; its ZITs are `tree_with_paths`' in
//! `tests/vcs/git_vcs_tree_writes.rs`.

/// The first refusal, by kind in this order: a path unusable or not as stored (the first in the order given), an
/// overlap, a folder in `from`, a folder in `base`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TreeWithPathsRefusal {
    /// `path` is empty, holds a NUL or starts with `-`.
    Unusable { path: String },
    /// `path` is not written as a tree stores it: a leading or trailing `/`, or an empty, `.` or `..` part.
    NotAsStored { path: String },
    /// `inner` lies inside `folder`, another of the paths given.
    Overlap { folder: String, inner: String },
    /// `path` names a folder in `from`.
    FolderInFrom { path: String },
    /// `path` is absent from `from` and names a folder in `base`.
    FolderInBase { path: String },
}
