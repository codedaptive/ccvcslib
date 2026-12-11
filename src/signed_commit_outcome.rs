//! `SignedCommitOutcome`: what `commit_tree_signed_if_configured` answers, the commit made or the signer's failure.
//!
//! No sibling unit tests: plain data with no logic; what each variant holds is tested through
//! `commit_tree_signed_if_configured` in `tests/vcs/git_vcs_signed_commits.rs`.

use super::Revision;

/// The outcome of question 54's commit made signed when git's configuration says commits are signed (section 27,
/// question 90).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignedCommitOutcome {
    /// The commit was written: `commit` is its id, and `signed` says whether git signed it (true exactly when its
    /// configuration says commits are signed). No ref moved.
    Committed { commit: Revision, signed: bool },
    /// The signing run exited non-zero, so no signed commit exists; the unsigned commit written first is left
    /// unreferenced. `output` is that run's stderr as text, bytes that are not UTF-8 replaced, which holds the
    /// signer's own words.
    SigningFailed { output: String },
}
