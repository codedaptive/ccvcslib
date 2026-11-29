//! `HookedCommit`: what `commit_with_hooks` answers, the commit made or the hook that refused it.
//!
//! No sibling unit tests: plain data with no logic; what each variant holds is tested through `commit_with_hooks` in
//! `tests/vcs/git_vcs_commit_writes.rs`.

use super::{CommitHook, Revision};

/// The outcome of a commit made only once the repository's pre-commit and commit-msg hooks have run and neither
/// refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HookedCommit {
    /// Both hooks passed (or were missing): `commit` is the new commit's id and `message` the message it holds, as
    /// commit-msg left it, byte for byte, so the caller can read its trailers. No ref moved.
    Committed { commit: Revision, message: String },
    /// `hook` exited non-zero and nothing was committed. `exit` is the hook's exit code (128 plus the signal for a
    /// hook killed by one); `output` is the run's stdout then its stderr, as text, bytes that are not UTF-8 replaced.
    Refused { hook: CommitHook, exit: i32, output: String },
}
