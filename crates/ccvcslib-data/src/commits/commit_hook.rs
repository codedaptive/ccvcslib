//! `CommitHook`: which of the repository's hooks refused a `commit_with_hooks`.
//!
//! No sibling unit tests: plain data with no logic; what each value means is tested through `commit_with_hooks` in
//! `tests/vcs/git_vcs_commit_writes.rs`.

/// One of the two hooks `commit_with_hooks` has git run before it makes the commit, named in a `Refused` answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommitHook {
    /// The pre-commit hook, run first, against a private index holding the tree to commit.
    PreCommit,
    /// The commit-msg hook, run after pre-commit passed, on a file holding the message; it may edit the message.
    CommitMsg,
}
