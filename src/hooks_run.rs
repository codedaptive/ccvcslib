//! `HooksRun`: what `commit_with_hooks_run` answers, the tree and message the hooks left or the hook that refused.
//!
//! No sibling unit tests: plain data with no logic; what each variant holds is tested through `commit_with_hooks` in
//! `tests/vcs/git_vcs_commit_writes.rs`.

use super::{CommitHook, Revision};

/// The outcome of running the repository's pre-commit and commit-msg hooks on a tree against a private index.
pub(crate) enum HooksRun {
    /// Both hooks passed (or were missing): `tree` is the private index's tree as the hooks left it and `message` the
    /// message as commit-msg left it.
    Hooked { tree: Revision, message: String },
    /// `hook` exited non-zero: `exit` is its exit code and `output` its stdout then stderr as lossy text.
    Refused { hook: CommitHook, exit: i32, output: String },
}
