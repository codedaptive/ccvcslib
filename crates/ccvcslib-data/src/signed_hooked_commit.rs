//! `SignedHookedCommit`: what `commit_with_hooks_signed_if_configured` answers, the commit made, the hook that refused
//! it or the signer's failure.
//!
//! No sibling unit tests: plain data with no logic; what each variant holds is tested through
//! `commit_with_hooks_signed_if_configured` in `tests/vcs/git_vcs_signed_commits.rs`.

use super::{CommitHook, Revision};

/// The outcome of a commit made only once the repository's pre-commit and commit-msg hooks have run and neither
/// refused, signed when git's configuration says commits are signed (section 27, question 91).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignedHookedCommit {
    /// Both hooks passed (or were missing) and the commit was written: `commit` is its id, `message` the message it
    /// holds, as commit-msg left it, byte for byte, and `signed` says whether git signed it (true exactly when its
    /// configuration says commits are signed). No ref moved.
    Committed { commit: Revision, message: String, signed: bool },
    /// `hook` exited non-zero, nothing was committed and no signing run started. `exit` is the hook's exit code (128
    /// plus the signal for a hook killed by one); `output` is the run's stdout then its stderr, as text, bytes that are
    /// not UTF-8 replaced.
    Refused { hook: CommitHook, exit: i32, output: String },
    /// The hooks ran and the signing run exited non-zero, so no signed commit exists; the unsigned commit written
    /// first is left unreferenced. `output` is that run's stderr as text, bytes that are not UTF-8 replaced, which
    /// holds the signer's own words.
    SigningFailed { output: String },
}
