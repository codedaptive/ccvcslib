//! `git_commit_tree_signed_if_configured`: question 90, question 54's commit signed when git's configuration says
//! commits are signed (section 27).
//!
//! Its refusal before any run is covered by git_commit_tree_signed_if_configured_tests.rs; what git records by
//! tests/vcs/git_vcs_signed_commits.rs.

use super::commit_tree_as_configured::commit_tree_as_configured;
use super::commit_tree_refusals::commit_tree_refusals;
use super::git_commit_gpgsign::git_commit_gpgsign;
use super::{GitEnvPolicy, Person, Revision, SignedCommitOutcome, VcsError};
use std::path::Path;

/// `commit_tree_refusals` before anything runs (Failed, no exit status), then `git_commit_gpgsign`'s bounded read of
/// `commit.gpgsign` in `dir` (a value git cannot read as a boolean is Failed and nothing is written), then
/// `commit_tree_as_configured` signing exactly when that read says true.
pub(crate) fn git_commit_tree_signed_if_configured(
    policy: GitEnvPolicy,
    dir: &Path,
    tree: &Revision,
    parents: &[Revision],
    message: &str,
    author: Option<&Person>,
    committer: Option<&Person>,
) -> Result<SignedCommitOutcome, VcsError> {
    commit_tree_refusals(tree, parents, message, author, committer)?;
    let sign = git_commit_gpgsign(policy, dir)?;
    commit_tree_as_configured(policy, dir, tree, parents, message, author, committer, sign)
}
