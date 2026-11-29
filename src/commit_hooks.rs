//! `CommitHooks`: whether `commit_index` lets the repository's hooks run.
//!
//! No sibling unit tests: it is plain data with no logic; what each value does is tested through `commit_index` in
//! `tests/vcs/git_vcs_commit_writes.rs`.

/// Whether a commit runs the repository's hooks. Git runs them as part of committing; the library never finds, lists
/// or runs a hook itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommitHooks {
    /// No hook runs: the commit passes `--no-verify` and `core.hooksPath` set to an empty path, which outranks any
    /// hooks path the repository or the user's config sets.
    Off,
    /// A plain `git commit`: the repository's hooks and its `core.hooksPath` apply, and git runs them (pre-commit and
    /// commit-msg among them).
    On,
}
