/// The working copy’s sparse patterns and cone setting, tested through
/// `sparse_patterns` in `tests/vcs/git_vcs_sparse_patterns.rs`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SparsePatterns {
    /// Full patterns in file order, even when sparse checkout is disabled.
    pub patterns: Vec<String>,
    /// `core.sparseCheckoutCone` as git reads it, false when unset.
    pub cone: bool,
}
